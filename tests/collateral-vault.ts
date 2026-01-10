import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CollateralVault } from "../target/types/collateral_vault";
import { Keypair, PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";

describe("collateral-vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.CollateralVault as Program<CollateralVault>;
  const connection = provider.connection;

  // Accounts
  const admin = Keypair.generate();
  const user1 = Keypair.generate();
  const user2 = Keypair.generate();
  const attacker = Keypair.generate();
  const mockProgram = Keypair.generate(); // Mock authorized program

  let mint: PublicKey;
  let authorityPda: PublicKey;
  let user1VaultPda: PublicKey;
  let user1VaultTokenPda: PublicKey;
  let user2VaultPda: PublicKey;
  let user2VaultTokenPda: PublicKey;
  let user1TokenAccount: PublicKey;
  let user2TokenAccount: PublicKey;
  let attackerTokenAccount: PublicKey;

  const DECIMALS = 6;
  const INITIAL_MINT_AMOUNT = 1_000_000 * 10 ** DECIMALS;

  before(async () => {
    console.log("Airdropping SOL...");
    
    for (const account of [admin, user1, user2, attacker]) {
      const airdrop = await connection.requestAirdrop(
        account.publicKey,
        10 * LAMPORTS_PER_SOL
      );
      await connection.confirmTransaction(airdrop);
    }

    console.log("Creating mint...");
    mint = await createMint(
      connection,
      admin,
      admin.publicKey,
      null,
      DECIMALS
    );
    console.log("Mint:", mint.toBase58());

    // Derive PDAs
    [authorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("authority")],
      program.programId
    );

    [user1VaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), user1.publicKey.toBuffer()],
      program.programId
    );

    [user1VaultTokenPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_token"), user1VaultPda.toBuffer()],
      program.programId
    );

    [user2VaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), user2.publicKey.toBuffer()],
      program.programId
    );

    [user2VaultTokenPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_token"), user2VaultPda.toBuffer()],
      program.programId
    );

    console.log("Creating user token accounts...");
    user1TokenAccount = await createAccount(connection, user1, mint, user1.publicKey);
    user2TokenAccount = await createAccount(connection, user2, mint, user2.publicKey);
    attackerTokenAccount = await createAccount(connection, attacker, mint, attacker.publicKey);

    console.log("Minting tokens to users...");
    await mintTo(connection, admin, mint, user1TokenAccount, admin, INITIAL_MINT_AMOUNT);
    await mintTo(connection, admin, mint, user2TokenAccount, admin, INITIAL_MINT_AMOUNT);
    await mintTo(connection, admin, mint, attackerTokenAccount, admin, INITIAL_MINT_AMOUNT);

    console.log("Setup complete!\n");
  });

  // =========================================
  // AUTHORITY TESTS
  // =========================================
  describe("Authority Management", () => {
    it("initializes authority", async () => {
      const tx = await program.methods
        .initializeAuthority()
        .accountsStrict({
          authority: authorityPda,
          admin: admin.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      console.log("Initialize authority tx:", tx);

      const authority = await program.account.vaultAuthority.fetch(authorityPda);
      assert.equal(authority.admin.toBase58(), admin.publicKey.toBase58());
      assert.equal(authority.paused, false);
      assert.equal(authority.totalVaults.toNumber(), 0);
      assert.equal(authority.authorizedPrograms.length, 0);
    });

    it("authorizes a program", async () => {
      const tx = await program.methods
        .authorizeProgram(mockProgram.publicKey)
        .accountsStrict({
          authority: authorityPda,
          admin: admin.publicKey,
        })
        .signers([admin])
        .rpc();

      console.log("Authorize program tx:", tx);

      const authority = await program.account.vaultAuthority.fetch(authorityPda);
      assert.equal(authority.authorizedPrograms.length, 1);
      assert.equal(authority.authorizedPrograms[0].toBase58(), mockProgram.publicKey.toBase58());
    });

    it("fails when non-admin tries to authorize", async () => {
      const fakeProgram = Keypair.generate();
      try {
        await program.methods
          .authorizeProgram(fakeProgram.publicKey)
          .accountsStrict({
            authority: authorityPda,
            admin: attacker.publicKey,
          })
          .signers([attacker])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "Unauthorized");
      }
    });

    it("fails to authorize same program twice", async () => {
      try {
        await program.methods
          .authorizeProgram(mockProgram.publicKey)
          .accountsStrict({
            authority: authorityPda,
            admin: admin.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "ProgramAlreadyAuthorized");
      }
    });
  });

  // =========================================
  // VAULT INITIALIZATION TESTS
  // =========================================
  describe("Vault Initialization", () => {
    it("user1 initializes their vault", async () => {
      const tx = await program.methods
        .initializeVault()
        .accountsStrict({
          authority: authorityPda,
          vault: user1VaultPda,
          mint: mint,
          vaultTokenAccount: user1VaultTokenPda,
          user: user1.publicKey,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        })
        .signers([user1])
        .rpc();

      console.log("User1 initialize vault tx:", tx);

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.owner.toBase58(), user1.publicKey.toBase58());
      assert.equal(vault.tokenMint.toBase58(), mint.toBase58());
      assert.equal(vault.totalBalance.toNumber(), 0);
      assert.equal(vault.lockedBalance.toNumber(), 0);
      assert.equal(vault.availableBalance.toNumber(), 0);
      assert.equal(vault.totalDeposited.toNumber(), 0);
      assert.equal(vault.totalWithdrawn.toNumber(), 0);
      assert.ok(vault.createdAt.toNumber() > 0);
    });

    it("user2 initializes their vault", async () => {
      await program.methods
        .initializeVault()
        .accountsStrict({
          authority: authorityPda,
          vault: user2VaultPda,
          mint: mint,
          vaultTokenAccount: user2VaultTokenPda,
          user: user2.publicKey,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        })
        .signers([user2])
        .rpc();

      const authority = await program.account.vaultAuthority.fetch(authorityPda);
      assert.equal(authority.totalVaults.toNumber(), 2);
    });
  });

  // =========================================
  // DEPOSIT TESTS
  // =========================================
  describe("Deposit", () => {
    const depositAmount = 100_000 * 10 ** DECIMALS;

    it("user1 deposits tokens", async () => {
      const tx = await program.methods
        .deposit(new anchor.BN(depositAmount))
        .accountsStrict({
          vault: user1VaultPda,
          vaultTokenAccount: user1VaultTokenPda,
          userTokenAccount: user1TokenAccount,
          user: user1.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user1])
        .rpc();

      console.log("User1 deposit tx:", tx);

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.totalBalance.toNumber(), depositAmount);
      assert.equal(vault.availableBalance.toNumber(), depositAmount);
      assert.equal(vault.totalDeposited.toNumber(), depositAmount);
      assert.equal(vault.lockedBalance.toNumber(), 0);
    });

    it("user2 deposits tokens", async () => {
      await program.methods
        .deposit(new anchor.BN(depositAmount))
        .accountsStrict({
          vault: user2VaultPda,
          vaultTokenAccount: user2VaultTokenPda,
          userTokenAccount: user2TokenAccount,
          user: user2.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user2])
        .rpc();

      const vault = await program.account.collateralVault.fetch(user2VaultPda);
      assert.equal(vault.totalBalance.toNumber(), depositAmount);
    });

    it("fails to deposit zero amount", async () => {
      try {
        await program.methods
          .deposit(new anchor.BN(0))
          .accountsStrict({
            vault: user1VaultPda,
            vaultTokenAccount: user1VaultTokenPda,
            userTokenAccount: user1TokenAccount,
            user: user1.publicKey,
            tokenProgram: TOKEN_PROGRAM_ID,
          })
          .signers([user1])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "ZeroAmount");
      }
    });

    it("allows multiple deposits", async () => {
      const additionalDeposit = 50_000 * 10 ** DECIMALS;
      
      await program.methods
        .deposit(new anchor.BN(additionalDeposit))
        .accountsStrict({
          vault: user1VaultPda,
          vaultTokenAccount: user1VaultTokenPda,
          userTokenAccount: user1TokenAccount,
          user: user1.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user1])
        .rpc();

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.totalBalance.toNumber(), depositAmount + additionalDeposit);
      assert.equal(vault.totalDeposited.toNumber(), depositAmount + additionalDeposit);
    });
  });

  // =========================================
  // LOCK COLLATERAL TESTS
  // =========================================
  describe("Lock Collateral", () => {
    const lockAmount = 50_000 * 10 ** DECIMALS;

    it("admin locks user1 collateral", async () => {
      const tx = await program.methods
        .lockCollateral(new anchor.BN(lockAmount))
        .accountsStrict({
          authority: authorityPda,
          vault: user1VaultPda,
          vaultOwner: user1.publicKey,
          caller: admin.publicKey,
        })
        .signers([admin])
        .rpc();

      console.log("Lock collateral tx:", tx);

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.lockedBalance.toNumber(), lockAmount);
      assert.equal(vault.availableBalance.toNumber(), 100_000 * 10 ** DECIMALS);
    });

    it("authorized program can lock collateral", async () => {
      const additionalLock = 10_000 * 10 ** DECIMALS;
      
      await program.methods
        .lockCollateral(new anchor.BN(additionalLock))
        .accountsStrict({
          authority: authorityPda,
          vault: user1VaultPda,
          vaultOwner: user1.publicKey,
          caller: mockProgram.publicKey,
        })
        .signers([mockProgram])
        .rpc();

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.lockedBalance.toNumber(), lockAmount + additionalLock);
    });

    it("fails when unauthorized tries to lock", async () => {
      try {
        await program.methods
          .lockCollateral(new anchor.BN(1000))
          .accountsStrict({
            authority: authorityPda,
            vault: user1VaultPda,
            vaultOwner: user1.publicKey,
            caller: attacker.publicKey,
          })
          .signers([attacker])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "UnauthorizedProgram");
      }
    });

    it("fails to lock more than available", async () => {
      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      const tooMuch = vault.availableBalance.toNumber() + 1;

      try {
        await program.methods
          .lockCollateral(new anchor.BN(tooMuch))
          .accountsStrict({
            authority: authorityPda,
            vault: user1VaultPda,
            vaultOwner: user1.publicKey,
            caller: admin.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "InsufficientAvailableBalance");
      }
    });
  });

  // =========================================
  // WITHDRAW TESTS
  // =========================================
  describe("Withdraw", () => {
    it("user1 withdraws unlocked tokens", async () => {
      const withdrawAmount = 25_000 * 10 ** DECIMALS;
      const balanceBefore = await getAccount(connection, user1TokenAccount);

      const tx = await program.methods
        .withdraw(new anchor.BN(withdrawAmount))
        .accountsStrict({
          vault: user1VaultPda,
          vaultTokenAccount: user1VaultTokenPda,
          userTokenAccount: user1TokenAccount,
          user: user1.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user1])
        .rpc();

      console.log("Withdraw tx:", tx);

      const balanceAfter = await getAccount(connection, user1TokenAccount);
      assert.equal(
        Number(balanceAfter.amount) - Number(balanceBefore.amount),
        withdrawAmount
      );

      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(vault.totalWithdrawn.toNumber(), withdrawAmount);
    });

    it("fails to withdraw more than available", async () => {
      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      const tooMuch = vault.availableBalance.toNumber() + 1;

      try {
        await program.methods
          .withdraw(new anchor.BN(tooMuch))
          .accountsStrict({
            vault: user1VaultPda,
            vaultTokenAccount: user1VaultTokenPda,
            userTokenAccount: user1TokenAccount,
            user: user1.publicKey,
            tokenProgram: TOKEN_PROGRAM_ID,
          })
          .signers([user1])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "InsufficientAvailableBalance");
      }
    });

    it("fails when attacker tries to withdraw", async () => {
      try {
        await program.methods
          .withdraw(new anchor.BN(1000))
          .accountsStrict({
            vault: user1VaultPda,
            vaultTokenAccount: user1VaultTokenPda,
            userTokenAccount: attackerTokenAccount,
            user: attacker.publicKey,
            tokenProgram: TOKEN_PROGRAM_ID,
          })
          .signers([attacker])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.ok(
          err.message.includes("seeds") ||
          err.message.includes("Unauthorized") ||
          err.message.includes("ConstraintSeeds")
        );
      }
    });
  });

  // =========================================
  // UNLOCK COLLATERAL TESTS
  // =========================================
  describe("Unlock Collateral", () => {
    it("admin unlocks user1 collateral", async () => {
      const unlockAmount = 20_000 * 10 ** DECIMALS;
      const vaultBefore = await program.account.collateralVault.fetch(user1VaultPda);

      await program.methods
        .unlockCollateral(new anchor.BN(unlockAmount))
        .accountsStrict({
          authority: authorityPda,
          vault: user1VaultPda,
          vaultOwner: user1.publicKey,
          caller: admin.publicKey,
        })
        .signers([admin])
        .rpc();

      const vaultAfter = await program.account.collateralVault.fetch(user1VaultPda);
      assert.equal(
        vaultAfter.lockedBalance.toNumber(),
        vaultBefore.lockedBalance.toNumber() - unlockAmount
      );
      assert.equal(
        vaultAfter.availableBalance.toNumber(),
        vaultBefore.availableBalance.toNumber() + unlockAmount
      );
    });

    it("fails when unauthorized tries to unlock", async () => {
      try {
        await program.methods
          .unlockCollateral(new anchor.BN(1000))
          .accountsStrict({
            authority: authorityPda,
            vault: user1VaultPda,
            vaultOwner: user1.publicKey,
            caller: attacker.publicKey,
          })
          .signers([attacker])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "UnauthorizedProgram");
      }
    });

    it("fails to unlock more than locked", async () => {
      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      const tooMuch = vault.lockedBalance.toNumber() + 1;

      try {
        await program.methods
          .unlockCollateral(new anchor.BN(tooMuch))
          .accountsStrict({
            authority: authorityPda,
            vault: user1VaultPda,
            vaultOwner: user1.publicKey,
            caller: admin.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "InsufficientBalance");
      }
    });
  });

  // =========================================
  // TRANSFER COLLATERAL (LIQUIDATION) TESTS
  // =========================================
  describe("Transfer Collateral (Liquidation)", () => {
    it("admin transfers collateral from user1 to user2", async () => {
      const transferAmount = 10_000 * 10 ** DECIMALS;
      const user1VaultBefore = await program.account.collateralVault.fetch(user1VaultPda);
      const user2VaultBefore = await program.account.collateralVault.fetch(user2VaultPda);

      const tx = await program.methods
        .transferCollateral(new anchor.BN(transferAmount))
        .accountsStrict({
          authority: authorityPda,
          fromVault: user1VaultPda,
          fromOwner: user1.publicKey,
          toVault: user2VaultPda,
          toOwner: user2.publicKey,
          fromTokenAccount: user1VaultTokenPda,
          toTokenAccount: user2VaultTokenPda,
          tokenProgram: TOKEN_PROGRAM_ID,
          caller: admin.publicKey,
        })
        .signers([admin])
        .rpc();

      console.log("Transfer collateral tx:", tx);

      const user1VaultAfter = await program.account.collateralVault.fetch(user1VaultPda);
      const user2VaultAfter = await program.account.collateralVault.fetch(user2VaultPda);

      assert.equal(
        user1VaultAfter.totalBalance.toNumber(),
        user1VaultBefore.totalBalance.toNumber() - transferAmount
      );
      assert.equal(
        user1VaultAfter.lockedBalance.toNumber(),
        user1VaultBefore.lockedBalance.toNumber() - transferAmount
      );

      assert.equal(
        user2VaultAfter.totalBalance.toNumber(),
        user2VaultBefore.totalBalance.toNumber() + transferAmount
      );
      assert.equal(
        user2VaultAfter.availableBalance.toNumber(),
        user2VaultBefore.availableBalance.toNumber() + transferAmount
      );
    });

    it("fails when unauthorized tries to transfer", async () => {
      try {
        await program.methods
          .transferCollateral(new anchor.BN(1000))
          .accountsStrict({
            authority: authorityPda,
            fromVault: user1VaultPda,
            fromOwner: user1.publicKey,
            toVault: user2VaultPda,
            toOwner: user2.publicKey,
            fromTokenAccount: user1VaultTokenPda,
            toTokenAccount: user2VaultTokenPda,
            tokenProgram: TOKEN_PROGRAM_ID,
            caller: attacker.publicKey,
          })
          .signers([attacker])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "UnauthorizedProgram");
      }
    });

    it("fails to transfer more than locked", async () => {
      const vault = await program.account.collateralVault.fetch(user1VaultPda);
      const tooMuch = vault.lockedBalance.toNumber() + 1;

      try {
        await program.methods
          .transferCollateral(new anchor.BN(tooMuch))
          .accountsStrict({
            authority: authorityPda,
            fromVault: user1VaultPda,
            fromOwner: user1.publicKey,
            toVault: user2VaultPda,
            toOwner: user2.publicKey,
            fromTokenAccount: user1VaultTokenPda,
            toTokenAccount: user2VaultTokenPda,
            tokenProgram: TOKEN_PROGRAM_ID,
            caller: admin.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "InsufficientBalance");
      }
    });
  });

  // =========================================
  // REVOKE PROGRAM TESTS
  // =========================================
  describe("Revoke Program", () => {
    it("admin revokes program authorization", async () => {
      const tx = await program.methods
        .revokeProgram(mockProgram.publicKey)
        .accountsStrict({
          authority: authorityPda,
          admin: admin.publicKey,
        })
        .signers([admin])
        .rpc();

      console.log("Revoke program tx:", tx);

      const authority = await program.account.vaultAuthority.fetch(authorityPda);
      assert.equal(authority.authorizedPrograms.length, 0);
    });

    it("revoked program can no longer lock", async () => {
      try {
        await program.methods
          .lockCollateral(new anchor.BN(1000))
          .accountsStrict({
            authority: authorityPda,
            vault: user1VaultPda,
            vaultOwner: user1.publicKey,
            caller: mockProgram.publicKey,
          })
          .signers([mockProgram])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "UnauthorizedProgram");
      }
    });

    it("fails to revoke non-existent program", async () => {
      const fakeProgram = Keypair.generate();
      try {
        await program.methods
          .revokeProgram(fakeProgram.publicKey)
          .accountsStrict({
            authority: authorityPda,
            admin: admin.publicKey,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have failed");
      } catch (err: any) {
        assert.include(err.message, "ProgramNotFound");
      }
    });
  });

  // =========================================
  // FINAL STATE
  // =========================================
  describe("Final State", () => {
    it("prints final state", async () => {
      const authority = await program.account.vaultAuthority.fetch(authorityPda);
      const user1Vault = await program.account.collateralVault.fetch(user1VaultPda);
      const user2Vault = await program.account.collateralVault.fetch(user2VaultPda);

      console.log("\n========================================");
      console.log("           FINAL STATE SUMMARY          ");
      console.log("========================================");
      
      console.log("\n📊 Vault Authority:");
      console.log(`   Admin: ${authority.admin.toBase58()}`);
      console.log(`   Paused: ${authority.paused}`);
      console.log(`   Total Vaults: ${authority.totalVaults.toNumber()}`);
      console.log(`   Authorized Programs: ${authority.authorizedPrograms.length}`);

      console.log("\n👤 User1 Vault:");
      console.log(`   Owner: ${user1Vault.owner.toBase58()}`);
      console.log(`   Total Balance: ${user1Vault.totalBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Locked Balance: ${user1Vault.lockedBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Available Balance: ${user1Vault.availableBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Total Deposited: ${user1Vault.totalDeposited.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Total Withdrawn: ${user1Vault.totalWithdrawn.toNumber() / 10 ** DECIMALS}`);

      console.log("\n👤 User2 Vault:");
      console.log(`   Owner: ${user2Vault.owner.toBase58()}`);
      console.log(`   Total Balance: ${user2Vault.totalBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Locked Balance: ${user2Vault.lockedBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Available Balance: ${user2Vault.availableBalance.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Total Deposited: ${user2Vault.totalDeposited.toNumber() / 10 ** DECIMALS}`);
      console.log(`   Total Withdrawn: ${user2Vault.totalWithdrawn.toNumber() / 10 ** DECIMALS}`);

      console.log("\n========================================\n");
    });
  });
});