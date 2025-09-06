import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { RwaContract } from "../target/types/rwa_contract";
import { Keypair, PublicKey, SystemProgram, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  createMintToInstruction,
  getAssociatedTokenAddressSync,
  createTransferCheckedWithTransferHookInstruction,
} from "@solana/spl-token";
import { assert } from "chai";

describe("rwa_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.RwaContract as Program<RwaContract>;
  const provider = anchor.getProvider();

  let user1: Keypair;
  let user2: Keypair;
  let kycProvider: Keypair;
  let custodyProvider: Keypair;
  let rwaConfigPda: PublicKey;
  let rwaConfigBump: number;
  let assetMint: Keypair;
  const decimals = 6;
  const connection = provider.connection;
  const wallet = program.provider.wallet as anchor.Wallet;

  let sourceTokenAccount: PublicKey;
  let destinationTokenAccount: PublicKey;
  let extraAccountMetaListPDA: PublicKey;


  before(async () => {
    user1 = Keypair.generate();
    user2 = Keypair.generate();
    kycProvider = Keypair.generate();
    custodyProvider = Keypair.generate();

    [rwaConfigPda, rwaConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("rwa_config")],
      program.programId
    );

    await connection.requestAirdrop(user1.publicKey, 100 * anchor.web3.LAMPORTS_PER_SOL);
    await connection.requestAirdrop(user2.publicKey, 100 * anchor.web3.LAMPORTS_PER_SOL);
    await connection.requestAirdrop(kycProvider.publicKey, 100 * anchor.web3.LAMPORTS_PER_SOL);
    await connection.requestAirdrop(custodyProvider.publicKey, 100 * anchor.web3.LAMPORTS_PER_SOL);

    await program.methods.initializeRwaConfig(
        {
          transferFeeBps: 100,
          kycRequired: true,
          accreditationRequired: true,
          kycProvider: [kycProvider.publicKey],
          custodyProvider: [custodyProvider.publicKey],
          oracleProgram: program.programId,
          tokenizationFeeBps: new anchor.BN(100),
          assetClass: { realEstate: {} },
        }
    )
    .accounts({
        authority: program.provider.wallet.publicKey,
    })
    .rpc();
  });

  it("Verify User KYC", async () => {
    const [userProfilePda, userProfileBump] = PublicKey.findProgramAddressSync(
        [Buffer.from("user_profile"), user1.publicKey.toBuffer()],
        program.programId
    );

    try {
      await program.methods.verifyUserKyc()
        .accountsStrict({
            complianceOfficer: kycProvider.publicKey,
            userProfile: userProfilePda,
            rwaConfig: rwaConfigPda,
            systemProgram: SystemProgram.programId,
            userAccount: user1.publicKey,
        })
        .signers([kycProvider])
        .rpc();
    }
    catch(e){
      console.log(e);
    }

    const userProfile = await program.account.userProfile.fetch(userProfilePda);
    console.log("User Profile:", userProfile);
    console.log("KYC Verified:", userProfile.kycVerified);
    console.log("Accreditation Status:", userProfile.accreditationStatus);
    assert.ok(userProfile.kycVerified);
    assert.ok(userProfile.accreditationStatus.verified !== undefined);
  });

  it("Initialize Tokenize Request", async () => {
    const assetId = "asset123";
    const name = "My Real Estate";
    const assetClass = { realEstate: {} };
    const totalSupply = new anchor.BN(1000);
    const valuation = new anchor.BN(1000000);

    const [assetRecordPda, assetRecordBump] = PublicKey.findProgramAddressSync(
        [Buffer.from("asset_record"), Buffer.from(assetId)],
        program.programId
    );

    await program.methods.initializeTokenizeRequest(
        {
            assetId,
            name,
            assetClass,
            totalSupply,
            valuation,
        }
    )
    .accountsStrict({
        creator: user1.publicKey,
        assetRecord: assetRecordPda,
        systemProgram: SystemProgram.programId,
    })
    .signers([user1])
    .rpc();

    const assetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    console.log("Asset Record:", assetRecord);
    assert.ok(assetRecord.assetId === assetId);
    assert.ok(assetRecord.name === name);
    assert.ok(assetRecord.creator.equals(user1.publicKey));
  });

  it("Verify Asset", async () => {
    const assetId = "asset123";

    const [assetRecordPda, assetRecordBump] = PublicKey.findProgramAddressSync(
        [Buffer.from("asset_record"), Buffer.from(assetId)],
        program.programId
    );

    await program.methods.verifyAsset()
        .accountsStrict({
            custodyOfficer: custodyProvider.publicKey,
            asset: assetRecordPda,
            rwaConfig: rwaConfigPda,
        })
        .signers([custodyProvider])
        .rpc();

    const assetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    console.log("Asset Record after verification:", assetRecord);
    assert.ok(assetRecord.isVerified);
    assert.ok(assetRecord.complianceStatus.approved !== undefined);
  });

  it("Tokenize Asset", async () => {
    const assetId = "asset123";
    const name = "My Real Estate Token";
    const symbol = "RET";
    const metadataUri = "https://example.com/ret.json";

    const [assetRecordPda, assetRecordBump] = PublicKey.findProgramAddressSync(
        [Buffer.from("asset_record"), Buffer.from(assetId)],
        program.programId
    );

    assetMint = Keypair.generate();
    
    const userProfile = PublicKey.findProgramAddressSync(
      [Buffer.from("user_profile"), user1.publicKey.toBuffer()],
       program.programId
    )[0];

    try {
      await program.methods.tokenizeAsset(
          {
              assetId,
              decimals,
              name,
              symbol,
              metadataUri,
          }
      )
      .accountsStrict({
          creator: user1.publicKey,
          userProfile: userProfile,
          assetRecord: assetRecordPda,
          assetMint: assetMint.publicKey,
          rwaConfig: rwaConfigPda,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
      })
      .signers([user1, assetMint])
      .rpc();
    }
    catch(e){
      console.log(e);
    }

    const assetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    console.log("Asset Record after tokenization:", assetRecord);
    const mint = await connection.getAccountInfo(assetMint.publicKey);
    console.log("mint", mint);
    // assert.ok(assetRecord.mint?.equals(assetMint.publicKey));
    // assert.ok(assetRecord.isActive);
  });

  it("initialize transfer-hook", async () => {
    const decimals = 6; // This should be 6 as per the RWA contract, but keeping it as 9 for now for consistency with the example.

    // Sender token account address
    sourceTokenAccount = getAssociatedTokenAddressSync(
      assetMint.publicKey,
      user1.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    destinationTokenAccount = getAssociatedTokenAddressSync(
      assetMint.publicKey,
      user2.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // ExtraAccountMetaList address
    // Store extra accounts required by the custom transfer hook instruction
    const [extraAccountMetaListPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("extra-account-metas"), assetMint.publicKey.toBuffer()],
      program.programId
    );

     const amount = 100 * 10 ** decimals;

    const transaction = new Transaction().add(
      createAssociatedTokenAccountInstruction(
        user1.publicKey,
        sourceTokenAccount,
        user1.publicKey,
        assetMint.publicKey,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      ),
      createAssociatedTokenAccountInstruction(
        user1.publicKey,
        destinationTokenAccount,
        user2.publicKey,
        assetMint.publicKey,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      ),
      createMintToInstruction(
        assetMint.publicKey,
        sourceTokenAccount,
        user1.publicKey,
        amount,
        [],
        TOKEN_2022_PROGRAM_ID
      )
    );
    try {
      const txSig = await sendAndConfirmTransaction(
        connection,
        transaction,
        [user1],
        // { skipPreflight: true, commitment: "confirmed"}
      );

      console.log(`Transaction Signature: ${txSig}`);

    }
    catch(e){
      console.log(e);
    }
    //  console.log("user1", user1.publicKey);
    //  console.log("sourceTokenAccount", sourceTokenAccount);
    //  console.log("destinationTokenAccount", destinationTokenAccount);
    //  console.log("extraAccountMetaListPDA", extraAccountMetaListPDA);
     const extraAccountMetasInfo = await connection.getAccountInfo(extraAccountMetaListPDA);
    //  console.log("assetmint", assetMint.publicKey);
    console.log("Extra accounts meta: " + extraAccountMetasInfo);

    if (extraAccountMetasInfo === null) {
      const initializeExtraAccountMetaListInstruction = await program.methods
      .initializeExtraAccountMetaList()
      .accountsStrict({
        mint: assetMint.publicKey,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        extraAccountMetaList: extraAccountMetaListPDA,
        payer: user1.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .instruction();

      const transaction = new Transaction().add(
        initializeExtraAccountMetaListInstruction
      );

      const txSig = await sendAndConfirmTransaction(
        connection,
        transaction,
        [user1],
        { skipPreflight: true, commitment: "confirmed"}
      );
      console.log("Transaction Signature:", txSig);
    }
  });



  it("Transfer Hook with Extra Account Meta", async () => {
    // 1 tokens
    const amount = 1 * 10 ** decimals;
    const amountBigInt = BigInt(amount);

    let transferInstructionWithHelper = await createTransferCheckedWithTransferHookInstruction( 
      connection,
      sourceTokenAccount,
      assetMint.publicKey,
      destinationTokenAccount,
      wallet.publicKey,
      amountBigInt,
      decimals,
      [],
      "confirmed",
      TOKEN_2022_PROGRAM_ID,
    );

    console.log("Extra accounts meta: " + extraAccountMetaListPDA);
    console.log("Transfer Instruction: " + JSON.stringify(transferInstructionWithHelper));
    
    const transaction = new Transaction().add(
      transferInstructionWithHelper
    );

    const txSig = await sendAndConfirmTransaction(
      connection,
      transaction,
      [wallet.payer],
      { skipPreflight: true }
    );
    console.log("Transfer Signature:", txSig);
  });
});

