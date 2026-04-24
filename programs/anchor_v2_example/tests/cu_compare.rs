//! CU comparison: Anchor 1.0.0 (v2) vs Anchor 0.32.1 (v1)
//!
//! Loads the v2 and v1 compiled `.so` files under the SAME program id inside
//! separate LiteSVM instances, runs each of the 7 instructions, parses the
//! "consumed X of Y compute units" program log, and prints a side-by-side
//! comparison table at the end.

use {
    anchor_lang::{
        solana_program::instruction::Instruction, InstructionData, ToAccountMetas,
    },
    anchor_lang::solana_program,
    anchor_lang::prelude::Pubkey,
    litesvm::LiteSVM,
    litesvm_token::{spl_token, MintTo},
    solana_keypair::{keypair_from_seed, Keypair},
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    std::collections::BTreeMap,
};

/// Create an SPL mint at a *deterministic* pubkey (seeded) so both programs
/// hit the same PDA bumps across runs.
fn create_mint_deterministic(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint_kp: &Keypair,
    decimals: u8,
) -> Pubkey {
    use solana_program::{program_pack::Pack, system_instruction};
    let mint_size = spl_token::state::Mint::LEN;
    let rent = svm.minimum_balance_for_rent_exemption(mint_size);

    let create_ix = system_instruction::create_account(
        &payer.pubkey(),
        &mint_kp.pubkey(),
        rent,
        mint_size as u64,
        &spl_token::id(),
    );
    let init_ix = spl_token::instruction::initialize_mint2(
        &spl_token::id(),
        &mint_kp.pubkey(),
        &payer.pubkey(),
        Some(&payer.pubkey()),
        decimals,
    )
    .unwrap();

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(
        &[create_ix, init_ix],
        Some(&payer.pubkey()),
        &blockhash,
    );
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer, mint_kp]).unwrap();
    svm.send_transaction(tx).unwrap();
    mint_kp.pubkey()
}

const V2_SO: &[u8] = include_bytes!("../../../target/deploy/anchor_v2_example.so");
const V1_SO: &[u8] =
    include_bytes!("../../../../anchor_v1_example/target/deploy/anchor_v1_example.so");

fn parse_cu(logs: &[String], program_id: &Pubkey) -> Option<u64> {
    let pid = program_id.to_string();
    let needle = format!("Program {pid} consumed ");
    for l in logs {
        if let Some(rest) = l.strip_prefix(&needle) {
            let n = rest.split_whitespace().next()?;
            return n.parse::<u64>().ok();
        }
    }
    None
}

fn new_svm(bytes: &[u8], program_id: Pubkey) -> LiteSVM {
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, bytes).unwrap();
    svm
}

fn send(svm: &mut LiteSVM, ix: Instruction, payer: &Keypair, signers: &[&Keypair]) -> Vec<String> {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    let res = svm.send_transaction(tx).expect("tx failed");
    res.logs
}

/// Runs the full 7-instruction sequence against one `.so` and returns a map
/// {instruction_name -> consumed CUs}.
fn bench(program_bytes: &[u8]) -> BTreeMap<&'static str, u64> {
    let program_id = anchor_v2_example::id();
    let mut svm = new_svm(program_bytes, program_id);
    let mut out = BTreeMap::new();

    // Fixed-seed keypairs so that derived addresses / PDA bumps are identical
    // across both programs — CU deltas then reflect code differences only.
    let payer = keypair_from_seed(&[1u8; 32]).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    // ================================================================
    // 1. initialize
    // ================================================================
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::Initialize {}.data(),
        anchor_v2_example::accounts::Initialize {}.to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("initialize", parse_cu(&logs, &program_id).unwrap());

    // ================================================================
    // 2. init_token_account (payer as owner) + mint some tokens to it
    // ================================================================
    let mint_a_kp = keypair_from_seed(&[0xAAu8; 32]).unwrap();
    let mint_b_kp = keypair_from_seed(&[0xBBu8; 32]).unwrap();
    let mint_a = create_mint_deterministic(&mut svm, &payer, &mint_a_kp, 6);
    let mint_b = create_mint_deterministic(&mut svm, &payer, &mint_b_kp, 6);

    let (payer_ta_a, _) = Pubkey::find_program_address(
        &[b"token-account", payer.pubkey().as_ref(), mint_a.as_ref()],
        &program_id,
    );

    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::InitTokenAccount {}.data(),
        anchor_v2_example::accounts::InitTokenAccount {
            signer: payer.pubkey(),
            token_account: payer_ta_a,
            mint: mint_a,
            system_program: solana_program::system_program::id(),
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("init_token_account", parse_cu(&logs, &program_id).unwrap());

    MintTo::new(&mut svm, &payer, &mint_a, &payer_ta_a, 1_000_000)
        .send()
        .unwrap();

    // ================================================================
    // 3. transfer_tokens (need a receiver + its token account)
    // ================================================================
    let receiver = keypair_from_seed(&[2u8; 32]).unwrap();
    svm.airdrop(&receiver.pubkey(), 1_000_000_000).unwrap();
    let (receiver_ta_a, _) = Pubkey::find_program_address(
        &[b"token-account", receiver.pubkey().as_ref(), mint_a.as_ref()],
        &program_id,
    );
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::InitTokenAccount {}.data(),
        anchor_v2_example::accounts::InitTokenAccount {
            signer: receiver.pubkey(),
            token_account: receiver_ta_a,
            mint: mint_a,
            system_program: solana_program::system_program::id(),
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&receiver.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&receiver]).unwrap();
    svm.send_transaction(tx).unwrap();

    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::TransferTokens { amount: 1_000 }.data(),
        anchor_v2_example::accounts::TransferToken {
            sender: payer.pubkey(),
            receiver: receiver.pubkey(),
            sender_token_account: payer_ta_a,
            recipient_token_account: receiver_ta_a,
            mint: mint_a,
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("transfer_tokens", parse_cu(&logs, &program_id).unwrap());

    // ================================================================
    // 4. close_token_account (close receiver's — it's now empty? no, it has 1000)
    // Close the receiver account after draining it back.
    // ================================================================
    // Drain receiver → payer
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::TransferTokens { amount: 1_000 }.data(),
        anchor_v2_example::accounts::TransferToken {
            sender: receiver.pubkey(),
            receiver: payer.pubkey(),
            sender_token_account: receiver_ta_a,
            recipient_token_account: payer_ta_a,
            mint: mint_a,
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&receiver.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&receiver]).unwrap();
    svm.send_transaction(tx).unwrap();

    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::CloseTokenAccount {}.data(),
        anchor_v2_example::accounts::CloseTokenAccount {
            signer: receiver.pubkey(),
            token_account: receiver_ta_a,
            mint: mint_a,
            system_program: solana_program::system_program::id(),
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&receiver.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&receiver]).unwrap();
    let res = svm.send_transaction(tx).unwrap();
    out.insert(
        "close_token_account",
        parse_cu(&res.logs, &program_id).unwrap(),
    );

    // ================================================================
    // 5. init_pool
    // ================================================================
    let (mint_authority_pda, _) =
        Pubkey::find_program_address(&[b"mint_authority".as_ref()], &program_id);

    let pool = Pubkey::find_program_address(
        &[b"pool".as_ref(), mint_a.as_ref(), mint_b.as_ref()],
        &program_id,
    )
    .0;
    let lp_mint = Pubkey::find_program_address(
        &[b"lp_mint".as_ref(), pool.as_ref()],
        &program_id,
    )
    .0;
    let token_a_vault = Pubkey::find_program_address(
        &[b"token_vault".as_ref(), pool.as_ref(), mint_a.as_ref()],
        &program_id,
    )
    .0;
    let token_b_vault = Pubkey::find_program_address(
        &[b"token_vault".as_ref(), pool.as_ref(), mint_b.as_ref()],
        &program_id,
    )
    .0;

    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::InitPool {
            pool_name: "Test Pool".to_string(),
        }
        .data(),
        anchor_v2_example::accounts::InitPool {
            signer: payer.pubkey(),
            mint_authority: mint_authority_pda,
            mint_a,
            mint_b,
            pool,
            token_a_vault,
            token_b_vault,
            lp_mint,
            system_program: solana_program::system_program::id(),
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("init_pool", parse_cu(&logs, &program_id).unwrap());

    // ================================================================
    // 6. add_liquidity  (need payer's ATA for mint_b + lp_mint)
    // ================================================================
    let (payer_ta_b, _) = Pubkey::find_program_address(
        &[b"token-account", payer.pubkey().as_ref(), mint_b.as_ref()],
        &program_id,
    );
    let (payer_ta_lp, _) = Pubkey::find_program_address(
        &[b"token-account", payer.pubkey().as_ref(), lp_mint.as_ref()],
        &program_id,
    );
    for (ata, mint) in [(payer_ta_b, mint_b), (payer_ta_lp, lp_mint)] {
        let ix = Instruction::new_with_bytes(
            program_id,
            &anchor_v2_example::instruction::InitTokenAccount {}.data(),
            anchor_v2_example::accounts::InitTokenAccount {
                signer: payer.pubkey(),
                token_account: ata,
                mint,
                system_program: solana_program::system_program::id(),
                token_program: spl_token::id(),
            }
            .to_account_metas(None),
        );
        send(&mut svm, ix, &payer, &[&payer]);
    }
    MintTo::new(&mut svm, &payer, &mint_b, &payer_ta_b, 2_000_000)
        .send()
        .unwrap();

    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::AddLiquidity {
            amount_a: 500_000,
            amount_b: 1_000_000,
        }
        .data(),
        anchor_v2_example::accounts::AddLiquidity {
            provider: payer.pubkey(),
            mint_a,
            mint_b,
            mint_authority: mint_authority_pda,
            pool,
            token_a_vault,
            token_b_vault,
            lp_mint,
            provider_token_a_account: payer_ta_a,
            provider_token_b_account: payer_ta_b,
            provider_lp_token_account: payer_ta_lp,
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("add_liquidity", parse_cu(&logs, &program_id).unwrap());

    // ================================================================
    // 7. remove_liquidity (burn half of the ~sqrt(500_000*1_000_000)=707_106 LP)
    // ================================================================
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::RemoveLiquidity {
            lp_amount: 353_553,
        }
        .data(),
        anchor_v2_example::accounts::RemoveLiquidity {
            provider: payer.pubkey(),
            mint_a,
            mint_b,
            mint_authority: mint_authority_pda,
            pool,
            token_a_vault,
            token_b_vault,
            lp_mint,
            provider_token_a_account: payer_ta_a,
            provider_token_b_account: payer_ta_b,
            provider_lp_token_account: payer_ta_lp,
            token_program: spl_token::id(),
        }
        .to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert("remove_liquidity", parse_cu(&logs, &program_id).unwrap());

    // ================================================================
    // 8. get_pool_reserves_eager (read-only, Account<Pool>)
    // ================================================================
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::GetPoolReservesEager {}.data(),
        anchor_v2_example::accounts::GetPoolReservesEager { pool }.to_account_metas(None),
    );
    let logs = send(&mut svm, ix, &payer, &[&payer]);
    out.insert(
        "get_pool_reserves_eager",
        parse_cu(&logs, &program_id).unwrap(),
    );

    // ================================================================
    // 9. get_pool_reserves_lazy (v2 only — instruction exists in v1 .so
    //    but is never dispatched on v1 since we key the result map anyway.
    //    We still try to send and just skip if the discriminator isn't
    //    registered in the program being benched.)
    // ================================================================
    let ix = Instruction::new_with_bytes(
        program_id,
        &anchor_v2_example::instruction::GetPoolReservesLazy {}.data(),
        anchor_v2_example::accounts::GetPoolReservesLazy { pool }.to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();
    if let Ok(res) = svm.send_transaction(tx) {
        if let Some(cu) = parse_cu(&res.logs, &program_id) {
            out.insert("get_pool_reserves_lazy", cu);
        }
    }

    out
}

#[test]
fn cu_compare_v2_vs_v1() {
    println!("\nBenching Anchor 1.0.0 (v2)...");
    let v2 = bench(V2_SO);
    println!("Benching Anchor 0.32.1 (v1)...");
    let v1 = bench(V1_SO);

    let order = [
        "initialize",
        "init_token_account",
        "transfer_tokens",
        "close_token_account",
        "init_pool",
        "add_liquidity",
        "remove_liquidity",
        "get_pool_reserves_eager",
    ];

    println!("\n");
    println!("┌──────────────────────┬────────────┬────────────┬────────────┬──────────┐");
    println!("│ instruction          │  v1 0.32.1 │  v2 1.0.0  │   Δ (v2-v1)│   %change│");
    println!("├──────────────────────┼────────────┼────────────┼────────────┼──────────┤");

    let mut total_v1: u64 = 0;
    let mut total_v2: u64 = 0;
    for name in order {
        let a = v1[name];
        let b = v2[name];
        total_v1 += a;
        total_v2 += b;
        let delta = b as i64 - a as i64;
        let pct = (delta as f64) / (a as f64) * 100.0;
        println!(
            "│ {:20} │ {:>10} │ {:>10} │ {:>+10} │ {:>+7.2}% │",
            name, a, b, delta, pct
        );
    }
    println!("├──────────────────────┼────────────┼────────────┼────────────┼──────────┤");
    let tdelta = total_v2 as i64 - total_v1 as i64;
    let tpct = (tdelta as f64) / (total_v1 as f64) * 100.0;
    println!(
        "│ {:20} │ {:>10} │ {:>10} │ {:>+10} │ {:>+7.2}% │",
        "TOTAL", total_v1, total_v2, tdelta, tpct
    );
    println!("└──────────────────────┴────────────┴────────────┴────────────┴──────────┘");

    // Lazy-account row: v2-only feature, compare against v2's own eager variant.
    if let (Some(&lazy), Some(&eager)) = (
        v2.get("get_pool_reserves_lazy"),
        v2.get("get_pool_reserves_eager"),
    ) {
        let delta = lazy as i64 - eager as i64;
        let pct = (delta as f64) / (eager as f64) * 100.0;
        println!("\nLazyAccount demo (v2 only — reads 2 u64 fields of Pool):");
        println!("┌──────────────────────┬────────────┬────────────┬────────────┬──────────┐");
        println!("│ variant              │    eager   │    lazy    │   Δ (lazy-eager)│ %chg │");
        println!("├──────────────────────┼────────────┼────────────┼────────────┼──────────┤");
        println!(
            "│ {:20} │ {:>10} │ {:>10} │ {:>+15} │ {:>+6.2}% │",
            "get_pool_reserves", eager, lazy, delta, pct
        );
        println!("└──────────────────────┴────────────┴────────────┴────────────┴──────────┘");
    }

    println!("\nv1 .so: {} bytes", V1_SO.len());
    println!("v2 .so: {} bytes", V2_SO.len());
}
