import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { RwaContract } from "../target/types/rwa_contract";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID, getAssociatedTokenAddressSync, ASSOCIATED_TOKEN_PROGRAM_ID, createAssociatedTokenAccountInstruction, createTransferCheckedWithTransferHookInstruction } from "@solana/spl-token";
import { assert, expect } from "chai";

describe("rwa_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.RwaContract as Program<RwaContract>;
  const provider = anchor.getProvider();

  // Test keypairs
  let authority: Keypair;
  let complianceOfficer: Keypair;
  let custodyOfficer: Keypair;
  let user: Keypair;
  let recipient: Keypair;
  let assetMint: Keypair;

  // PDAs
  let rwaConfigPda: PublicKey;
  let userProfilePda: PublicKey;
  let recipientProfilePda: PublicKey;
  let assetRecordPda: PublicKey;
  let extraAccountMetaListPda: PublicKey;

  // Token accounts
  let userTokenAccount: PublicKey;
  let recipientTokenAccount: PublicKey;

  // Test data
  const assetId = "PROP001";
  const assetName = "Test Property";
  const tokenSymbol = "TPR";
  const metadataUri = "https://example.com/metadata.json";

  // Event listeners
  let eventListeners: Array<() => void> = [];
  let capturedEvents: Array<any> = [];

  before(async () => {
    // Initialize keypairs
    authority = Keypair.generate();
    complianceOfficer = Keypair.generate();
    custodyOfficer = Keypair.generate();
    user = Keypair.generate();
    recipient = Keypair.generate();
    assetMint = Keypair.generate();

    // Airdrop SOL to test accounts
    await Promise.all([
      provider.connection.requestAirdrop(authority.publicKey, 5 * anchor.web3.LAMPORTS_PER_SOL),
      provider.connection.requestAirdrop(complianceOfficer.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL),
      provider.connection.requestAirdrop(custodyOfficer.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL),
      provider.connection.requestAirdrop(user.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL),
      provider.connection.requestAirdrop(recipient.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL),
    ]);

    // Wait for confirmations
    await new Promise(resolve => setTimeout(resolve, 1000));

    // Derive PDAs
    [rwaConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("rwa_config")],
      program.programId
    );

    [userProfilePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_profile"), user.publicKey.toBuffer()],
      program.programId
    );

    [recipientProfilePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_profile"), recipient.publicKey.toBuffer()],
      program.programId
    );

    [assetRecordPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("asset_record"), Buffer.from(assetId)],
      program.programId
    );

    [extraAccountMetaListPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("extra-account-metas"), assetMint.publicKey.toBuffer()],
      program.programId
    );

    // Derive token accounts
    userTokenAccount = getAssociatedTokenAddressSync(
      assetMint.publicKey,
      user.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID
    );

    recipientTokenAccount = getAssociatedTokenAddressSync(
      assetMint.publicKey,
      recipient.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID
    );

    console.log("   Test setup complete:");
    console.log("   Authority:", authority.publicKey.toString());
    console.log("   Compliance Officer:", complianceOfficer.publicKey.toString());
    console.log("   Custody Officer:", custodyOfficer.publicKey.toString());
    console.log("   User:", user.publicKey.toString());
    console.log("   Recipient:", recipient.publicKey.toString());
    console.log("   RWA Config PDA:", rwaConfigPda.toString());
    console.log("   User Profile PDA:", userProfilePda.toString());
    console.log("   Recipient Profile PDA:", recipientProfilePda.toString());
    console.log("   Asset Record PDA:", assetRecordPda.toString());
    console.log("   Extra Account Meta List PDA:", extraAccountMetaListPda.toString());
    console.log("   User Token Account:", userTokenAccount.toString());
    console.log("   Recipient Token Account:", recipientTokenAccount.toString());
  });

  after(async () => {
    // Clean up event listeners
    eventListeners.forEach(listener => listener());
  });

  it("Complete RWA tokenization flow with event capture", async () => {
    console.log("\n Starting complete RWA tokenization flow...\n");

    // Setup event listeners
    const setupEventListener = (eventName: string) => {
      const listener = program.addEventListener(eventName as any, (event, slot, signature) => {
        console.log(`📡 Event captured: ${eventName}`, {
          event,
          slot,
          signature
        });
        capturedEvents.push({
          name: eventName,
          event,
          slot,
          signature
        });
      });
      eventListeners.push(() => program.removeEventListener(listener));
      return listener;
    };

    // Register event listeners
    setupEventListener("userKycVerified");
    setupEventListener("assetInitialized");
    setupEventListener("assetVerified");
    setupEventListener("assetTokenMinted");
    setupEventListener("assetTokenTransferred");

    // Step 1: Initialize RWA Config
    console.log("📋 Step 1: Initialize RWA Config");
    const initRwaConfigArgs = {
      transferFeeBps: 250, // 2.5%
      kycRequired: true,
      accreditationRequired: true,
      kycProvider: [complianceOfficer.publicKey],
      custodyProvider: [custodyOfficer.publicKey],
      oracleProgram: SystemProgram.programId,
      tokenizationFeeBps: new anchor.BN(500), // 5%
      assetClass: { realEstate: {} }
    };

    const initConfigTx = await program.methods
      .initializeRwaConfig(initRwaConfigArgs)
      .accountsStrict({
        authority: authority.publicKey,
        rwaConfig: rwaConfigPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([authority])
      .rpc();

    console.log("   ✅ RWA Config initialized. Tx:", initConfigTx);

    // Verify config was created correctly
    const rwaConfig = await program.account.rwaConfig.fetch(rwaConfigPda);
    assert.equal(rwaConfig.admin.toString(), authority.publicKey.toString());
    assert.equal(rwaConfig.kycRequired, true);
    assert.equal(rwaConfig.accreditationRequired, true);
    console.log("   ✅ RWA Config verification passed");

    // Step 2: Verify User KYC
    console.log("\n Step 2: Verify User KYC");
    const verifyUserTx = await program.methods
      .verifyUserKyc()
      .accountsStrict({
        complianceOfficer: complianceOfficer.publicKey,
        userProfile: userProfilePda,
        userAccount: user.publicKey,
        rwaConfig: rwaConfigPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([complianceOfficer])
      .rpc();

    console.log("   ✅ User KYC verified. Tx:", verifyUserTx);

    // Verify user profile was created correctly
    const userProfile = await program.account.userProfile.fetch(userProfilePda);
    assert.equal(userProfile.creator.toString(), user.publicKey.toString());
    assert.equal(userProfile.kycVerified, true);
    console.log("   ✅ User Profile verification passed");

    // Wait a bit for events to propagate
    await new Promise(resolve => setTimeout(resolve, 2000));

    // Step 3: Initialize Tokenize Request (Create Asset Record)
    console.log("\n🏢 Step 3: Initialize Tokenize Request");
    const initTokenizeRequestArgs = {
      assetId: assetId,
      name: assetName,
      valuation: new anchor.BN(1000000), // $1M valuation
      totalSupply: new anchor.BN(1000000), // 1M tokens
      assetClass: { realEstate: {} }
    };

    const initTokenizeRequestTx = await program.methods
      .initializeTokenizeRequest(initTokenizeRequestArgs)
      .accountsStrict({
        creator: user.publicKey,
        assetRecord: assetRecordPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("   ✅ Tokenize request initialized. Tx:", initTokenizeRequestTx);

    // Verify asset record was created correctly
    const assetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    assert.equal(assetRecord.assetId, assetId);
    assert.equal(assetRecord.name, assetName);
    assert.equal(assetRecord.creator.toString(), user.publicKey.toString());
    assert.equal(assetRecord.isVerified, false);
    assert.equal(assetRecord.isActive, false);
    console.log("   ✅ Asset Record verification passed");

    // Wait a bit for events to propagate
    await new Promise(resolve => setTimeout(resolve, 2000));

    // Step 4: Verify Asset
    console.log("\n🔍 Step 4: Verify Asset");
    const verifyAssetTx = await program.methods
      .verifyAsset()
      .accountsStrict({
        custodyOfficer: custodyOfficer.publicKey,
        asset: assetRecordPda,
        rwaConfig: rwaConfigPda,
      })
      .signers([custodyOfficer])
      .rpc();

    console.log("   ✅ Asset verified. Tx:", verifyAssetTx);

    // Verify asset was marked as verified
    const verifiedAssetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    assert.equal(verifiedAssetRecord.isVerified, true);
    console.log("   ✅ Asset verification status confirmed");

    // Wait a bit for events to propagate
    await new Promise(resolve => setTimeout(resolve, 2000));

    // Step 5: Tokenize Asset (Create the actual token mint)
    console.log("\n🪙 Step 5: Tokenize Asset");
    const tokenizeAssetArgs = {
      assetId: assetId,
      name: assetName,
      symbol: tokenSymbol,
      decimals: 6,
      metadataUri: metadataUri,
    };

    const tokenizeAssetTx = await program.methods
      .tokenizeAsset(tokenizeAssetArgs)
      .accountsStrict({
        creator: user.publicKey,
        userProfile: userProfilePda,
        assetRecord: assetRecordPda,
        assetMint: assetMint.publicKey,
        rwaConfig: rwaConfigPda,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user, assetMint])
      .rpc();

    console.log("   ✅ Asset tokenized. Tx:", tokenizeAssetTx);

    // Verify tokenization was successful
    const tokenizedAssetRecord = await program.account.assetRecord.fetch(assetRecordPda);
    assert.equal(tokenizedAssetRecord.isActive, true);
    assert.equal(tokenizedAssetRecord.mint?.toString(), assetMint.publicKey.toString());
    console.log("   ✅ Asset tokenization verification passed");
    console.log("   🎯 Asset Mint:", assetMint.publicKey.toString());

    // Wait a bit for events to propagate
    await new Promise(resolve => setTimeout(resolve, 2000));

    // Step 6: Initialize Extra Account Meta List
    console.log("\n🔗 Step 6: Initialize Extra Account Meta List");
    const initExtraAccountMetaListTx = await program.methods
      .initializeExtraAccountMetaList()
      .accountsStrict({
        payer: user.publicKey,
        extraAccountMetaList: extraAccountMetaListPda,
        mint: assetMint.publicKey,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("  Extra Account Meta List initialized. Tx:", initExtraAccountMetaListTx);

    // Step 7: Verify Recipient User KYC (needed for transfer hook)
    console.log("\n👤 Step 7: Verify Recipient User KYC");
    const verifyRecipientTx = await program.methods
      .verifyUserKyc()
      .accountsStrict({
        complianceOfficer: complianceOfficer.publicKey,
        userProfile: recipientProfilePda,
        userAccount: recipient.publicKey,
        rwaConfig: rwaConfigPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([complianceOfficer])
      .rpc();

    console.log("   Recipient KYC verified. Tx:", verifyRecipientTx);

    // Step 8: Create User Token Account and Mint Asset Tokens
    console.log("\n Step 8: Create User Token Account and Mint Asset Tokens");
    
    // Create user's token account first
    const createUserTokenAccountIx = createAssociatedTokenAccountInstruction(
      user.publicKey, 
      userTokenAccount, 
      user.publicKey, 
      assetMint.publicKey, 
      TOKEN_2022_PROGRAM_ID
    );

    const createUserTokenAccountTx = new anchor.web3.Transaction().add(createUserTokenAccountIx);
    const createUserTokenAccountSignature = await provider.sendAndConfirm(createUserTokenAccountTx, [user]);
    console.log("   ✅ User token account created. Tx:", createUserTokenAccountSignature);

    const mintAmount = 1000000; 
    
    const mintAssetTx = await program.methods
      .mintAsset(new anchor.BN(mintAmount))
      .accountsStrict({
        creator: user.publicKey,
        userProfile: userProfilePda,
        assetRecord: assetRecordPda,
        assetMint: assetMint.publicKey,
        destinationTokenAccount: userTokenAccount,
        rwaConfig: rwaConfigPda,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("   ✅ Asset tokens minted. Tx:", mintAssetTx);

    // Wait for events to propagate
    await new Promise(resolve => setTimeout(resolve, 2000));

    // Step 9: Transfer Tokens (This should trigger the transfer hook)
    console.log("\n💸 Step 9: Transfer Tokens");
    
    // Create recipient token account instruction
    const createRecipientTokenAccountIx = createAssociatedTokenAccountInstruction(
      user.publicKey, 
      recipientTokenAccount,
      recipient.publicKey, 
      assetMint.publicKey, 
      TOKEN_2022_PROGRAM_ID
    );

    // Import transfer instruction for Token2022
    const { createTransferCheckedInstruction } = await import("@solana/spl-token");
    
    const transferAmount = 500000; // Transfer 0.5M tokens
    const decimals = 6; // From our mint setup
    
    const transferInstruction = await createTransferCheckedWithTransferHookInstruction(
      provider.connection,
      userTokenAccount,
      assetMint.publicKey, // mint is required for transfer_checked
      recipientTokenAccount,
      user.publicKey,
      BigInt(transferAmount),
      decimals,
      [],
      "confirmed",
      TOKEN_2022_PROGRAM_ID
    );

    const transferTransaction = new anchor.web3.Transaction().add(
      createRecipientTokenAccountIx,
      transferInstruction
    );

    const transferTxSignature = await provider.sendAndConfirm(transferTransaction, [user]);
    console.log("   Tokens transferred. Tx:", transferTxSignature);

    // Wait for final events to propagate
    await new Promise(resolve => setTimeout(resolve, 3000));

    // Verify Events
    console.log("\n Event Verification:");
    console.log(`   Total events captured: ${capturedEvents.length}`);
    
    capturedEvents.forEach((eventData, index) => {
      console.log(`   Event ${index + 1}: ${eventData.name}`);
      console.log(`     Data:`, JSON.stringify(eventData.event, null, 2));
    });

    // Verify we captured the expected events
    const expectedEvents = ["userKycVerified", "assetInitialized", "assetVerified", "assetTokenMinted", "assetTokenTransferred"];
    expectedEvents.forEach(expectedEvent => {
      const found = capturedEvents.some(e => e.name === expectedEvent);
      assert.isTrue(found, `Expected event ${expectedEvent} was not captured`);
      console.log(`   ✅ ${expectedEvent} event captured successfully`);
    });

    // Specific event verifications
    const userKycEvent = capturedEvents.find(e => e.name === "userKycVerified");
    if (userKycEvent) {
      assert.equal(userKycEvent.event.creator.toString(), user.publicKey.toString());
      assert.equal(userKycEvent.event.complianceOfficer.toString(), complianceOfficer.publicKey.toString());
      console.log("   ✅ userKycVerified event data verified");
    }

    const assetInitEvent = capturedEvents.find(e => e.name === "assetInitialized");
    if (assetInitEvent) {
      assert.equal(assetInitEvent.event.assetId, assetId);
      assert.equal(assetInitEvent.event.creator.toString(), user.publicKey.toString());
      assert.equal(assetInitEvent.event.name, assetName);
      console.log("   ✅ assetInitialized event data verified");
    }

    const assetVerifiedEvent = capturedEvents.find(e => e.name === "assetVerified");
    if (assetVerifiedEvent) {
      assert.equal(assetVerifiedEvent.event.assetId, assetId);
      assert.equal(assetVerifiedEvent.event.custodyOfficer.toString(), custodyOfficer.publicKey.toString());
      console.log("   ✅ assetVerified event data verified");
    }

    const assetTokenMintedEvent = capturedEvents.find(e => e.name === "assetTokenMinted");
    if (assetTokenMintedEvent) {
      assert.equal(assetTokenMintedEvent.event.assetId, assetId);
      assert.equal(assetTokenMintedEvent.event.creator.toString(), user.publicKey.toString());
      assert.equal(assetTokenMintedEvent.event.amount.toString(), mintAmount.toString());
      console.log("   ✅ assetTokenMinted event data verified");
    }

    const assetTokenTransferredEvent = capturedEvents.find(e => e.name === "assetTokenTransferred");
    if (assetTokenTransferredEvent) {
      assert.equal(assetTokenTransferredEvent.event.mint.toString(), assetMint.publicKey.toString());
      assert.equal(assetTokenTransferredEvent.event.from.toString(), userTokenAccount.toString());
      assert.equal(assetTokenTransferredEvent.event.to.toString(), recipientTokenAccount.toString());
      assert.equal(assetTokenTransferredEvent.event.amount.toString(), transferAmount.toString());
      console.log("   ✅ assetTokenTransferred event data verified");
      console.log("   Transfer hook event successfully triggered!");
    }

    console.log("\nComplete RWA tokenization flow completed successfully!");
    console.log("   Summary:");
    console.log(`   - RWA Config: ${rwaConfigPda.toString()}`);
    console.log(`   - User Profile: ${userProfilePda.toString()}`);
    console.log(`   - Recipient Profile: ${recipientProfilePda.toString()}`);
    console.log(`   - Asset Record: ${assetRecordPda.toString()}`);
    console.log(`   - Asset Mint: ${assetMint.publicKey.toString()}`);
    console.log(`   - Extra Account Meta List: ${extraAccountMetaListPda.toString()}`);
    console.log(`   - User Token Account: ${userTokenAccount.toString()}`);
    console.log(`   - Recipient Token Account: ${recipientTokenAccount.toString()}`);
    console.log(`   - Events Captured: ${capturedEvents.length}`);
    console.log(`   - Transfer Hook Successfully Tested: ✅`);
  });
});
