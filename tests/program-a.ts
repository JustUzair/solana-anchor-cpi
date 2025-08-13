import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { ProgramA } from "../target/types/program_a";

describe("program-a", () => {
  // Configure the client to use the local cluster.
  // This will use the environment we set with solana config from before
  anchor.setProvider(anchor.AnchorProvider.env());

  // get the workspace for program-a and program-b
  const programA = anchor.workspace.programA as Program<ProgramA>;
  const programB = anchor.workspace.programB as Program<ProgramA>;

  // Generate a new wallet that will be used as signer
  let signerWallet = anchor.web3.Keypair.generate();

  it("Is initialized!", async () => {
    // Get the PDA address using the same bump and seeds as defined in the program.
    let [pda_address, bump] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("BuildBear"), signerWallet.publicKey.toBuffer()],
      programA.programId
    );

    // we get some SOL to send and cover gas
    await requestAirdrop(anchor.getProvider().connection, pda_address, 500);

    // invoke program-a's initialize function and pass in the context required
    const tx = await programA.methods
      .initialize()
      .accounts({
        pdaAccount: pda_address,
        signer: signerWallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        programB: programB.programId,
      })
      .signers([signerWallet]) // set the signer of tx to the new signer we created
      .rpc();

    console.log("Your transaction signature", tx); // use the tx signature with solana-test-validator
  });
});

// Helper function to request airdrop
export async function requestAirdrop(
  connection: any,
  address: any,
  amount: any = 500
) {
  await connection.confirmTransaction(
    await connection.requestAirdrop(
      address,
      amount * anchor.web3.LAMPORTS_PER_SOL
    ),
    "confirmed"
  );
}
