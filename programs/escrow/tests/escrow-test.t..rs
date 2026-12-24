use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{
            instruction::Instruction,
            program_pack::Pack,
            system_program,
        },
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_clock::Clock,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_system_interface::instruction as system_instruction,
    solana_transaction::versioned::VersionedTransaction,
    spl_associated_token_account_interface::{
        address::get_associated_token_address,
        instruction::create_associated_token_account,
    },
    spl_token_interface::{
        instruction as token_instruction,
        state::{Account as TokenAccount, Mint},
        ID as TOKEN_PROGRAM_ID,
    },
};

const TOKEN_A_SUPPLY: u64 = 100;
const TOKEN_B_SUPPLY: u64 = 100;

struct Fixture {
    svm: LiteSVM,
    maker: Keypair,
    taker: Keypair,
    mint_a: Keypair,
    mint_b: Keypair,
    maker_ata_a: Pubkey,
    maker_ata_b: Pubkey,
    taker_ata_a: Pubkey,
    taker_ata_b: Pubkey,
}

fn load_program(svm: &mut LiteSVM) {
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/escrow.so"
    ));
    svm.add_program(escrow::id(), bytes).unwrap();
}

fn new_fixture() -> Fixture {
    let mut svm = LiteSVM::new();
    load_program(&mut svm);

    let maker = Keypair::new();
    let taker = Keypair::new();
    let mint_a = Keypair::new();
    let mint_b = Keypair::new();

    svm.airdrop(&maker.pubkey(), 10_000_000_000).unwrap();
    svm.airdrop(&taker.pubkey(), 10_000_000_000).unwrap();

    let mint_rent = svm.minimum_balance_for_rent_exemption(Mint::LEN);
    for mint in [&mint_a, &mint_b] {
        let ixs = [
            system_instruction::create_account(
                &maker.pubkey(),
                &mint.pubkey(),
                mint_rent,
                Mint::LEN as u64,
                &TOKEN_PROGRAM_ID,
            ),
            token_instruction::initialize_mint2(
                &TOKEN_PROGRAM_ID,
                &mint.pubkey(),
                &maker.pubkey(),
                None,
                6,
            )
            .unwrap(),
        ];
        send_ok(&mut svm, &ixs, &maker, &[&maker, mint]);
    }

    let maker_ata_a = get_associated_token_address(&maker.pubkey(), &mint_a.pubkey());
    let maker_ata_b = get_associated_token_address(&maker.pubkey(), &mint_b.pubkey());
    let taker_ata_a = get_associated_token_address(&taker.pubkey(), &mint_a.pubkey());
    let taker_ata_b = get_associated_token_address(&taker.pubkey(), &mint_b.pubkey());

    let create_atas = [
        create_associated_token_account(
            &maker.pubkey(),
            &maker.pubkey(),
            &mint_a.pubkey(),
            &TOKEN_PROGRAM_ID,
        ),
        create_associated_token_account(
            &maker.pubkey(),
            &maker.pubkey(),
            &mint_b.pubkey(),
            &TOKEN_PROGRAM_ID,
        ),
        create_associated_token_account(
            &maker.pubkey(),
            &taker.pubkey(),
            &mint_a.pubkey(),
            &TOKEN_PROGRAM_ID,
        ),
        create_associated_token_account(
            &maker.pubkey(),
            &taker.pubkey(),
            &mint_b.pubkey(),
            &TOKEN_PROGRAM_ID,
        ),
    ];
    send_ok(&mut svm, &create_atas, &maker, &[&maker]);

    let fund = [
        token_instruction::mint_to(
            &TOKEN_PROGRAM_ID,
            &mint_a.pubkey(),
            &maker_ata_a,
            &maker.pubkey(),
            &[],
            TOKEN_A_SUPPLY,
        )
        .unwrap(),
        token_instruction::mint_to(
            &TOKEN_PROGRAM_ID,
            &mint_b.pubkey(),
            &taker_ata_b,
            &maker.pubkey(),
            &[],
            TOKEN_B_SUPPLY,
        )
        .unwrap(),
    ];
    send_ok(&mut svm, &fund, &maker, &[&maker]);

    Fixture {
        svm,
        maker,
        taker,
        mint_a,
        mint_b,
        maker_ata_a,
        maker_ata_b,
        taker_ata_a,
        taker_ata_b,
    }
}

fn escrow_pda(maker: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"escrow", maker.as_ref()], &escrow::id()).0
}

fn vault_for(escrow: &Pubkey, mint_a: &Pubkey) -> Pubkey {
    get_associated_token_address(escrow, mint_a)
}

fn make_offer_ix(
    token_a_offered_amount: u64,
    token_b_wanted_amount: u64,
    expires_at: i64,
    maker: Pubkey,
    maker_ata_a: Pubkey,
    escrow: Pubkey,
    vault: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let accounts = escrow::accounts::MakeOffer {
        maker,
        escrow,
        token_mint_a,
        token_mint_b,
        maker_ata_a,
        vault,
        associated_token_program: spl_associated_token_account_interface::program::id(),
        token_program: TOKEN_PROGRAM_ID,
        system_program: system_program::ID,
    };
    let data = escrow::instruction::MakeOffer {
        token_a_offered_amount,
        token_b_wanted_amount,
        expires_at,
    }
    .data();

    Instruction {
        program_id: escrow::id(),
        accounts: accounts.to_account_metas(None),
        data,
    }
}

fn send_ok(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    if let Err(err) = svm.send_transaction(tx) {
        panic!(
            "transaction failed: {:?}\nlogs:\n{}",
            err.err,
            err.meta.pretty_logs()
        );
    }
}

fn read_escrow(svm: &LiteSVM, escrow: &Pubkey) -> escrow::Escrow {
    let account = svm.get_account(escrow).expect("escrow account missing");
    let mut data: &[u8] = &account.data;
    escrow::Escrow::try_deserialize(&mut data).unwrap()
}

fn token_balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
    let account = svm
        .get_account(token_account)
        .expect("token account missing");
    TokenAccount::unpack(&account.data)
        .expect("invalid token account")
        .amount
}

fn future(svm: &LiteSVM) -> i64 {
    let clock: Clock = svm.get_sysvar();
    clock.unix_timestamp + 3_600
}

#[test]
fn t01_make_offer_store_terms() {
    let mut f = new_fixture();
    let escrow = escrow_pda(&f.maker.pubkey());
    let vault = vault_for(&escrow, &f.mint_a.pubkey());
    let expires_at = future(&f.svm);
    let ix = make_offer_ix(
        100,
        50,
        expires_at,
        f.maker.pubkey(),
        f.maker_ata_a,
        escrow,
        vault,
        f.mint_a.pubkey(),
        f.mint_b.pubkey(),
    );

    send_ok(&mut f.svm, &[ix], &f.maker, &[&f.maker]);

    let e = read_escrow(&f.svm, &escrow);
    assert_eq!(e.initial_a, 100);
    assert_eq!(e.total_b_wanted, 50);
    assert_eq!(e.remaining_a, 100);
    assert_eq!(e.remaining_b, 50);
    assert_eq!(token_balance(&f.svm, &vault), 100);
    assert_eq!(token_balance(&f.svm, &f.maker_ata_a), 0);
    assert_eq!(token_balance(&f.svm, &f.maker_ata_b), 0);
}
