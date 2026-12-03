use and_or_distrib::{Proof, proof, type_tree, value_tree};

// Display-only stand-ins keep the three generic positions distinguishable.
struct P;
struct Q;
struct R;

fn main() {
    type Example = Proof<P, Q, R>;
    let proof = proof::<P, Q, R>();
    println!("and_or_distrib — ∀ {{P Q R : Prop}}, P ∧ (Q ∨ R) → (P ∧ Q) ∨ (P ∧ R)\n");
    println!("type tree:\n{}", type_tree::<P, Q, R>());
    println!("value tree:\n{}", value_tree(&proof));
    println!("type debug:\n{}\n", std::any::type_name::<Example>());
    println!("value debug:\n{proof:#?}\n");
    println!("{}", and_or_distrib::lean());
}
