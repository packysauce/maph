//! The rendered Lean is checked by Lean itself, and a tampered copy must fail.

use std::process::{Command, Output};

fn lean_check(tag: &str, body: &str) -> Output {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let file =
        std::env::temp_dir().join(format!("and_or_distrib_{}_{tag}.lean", std::process::id()));
    std::fs::write(&file, body).expect("write Lean proof");
    let result = Command::new("lake")
        .args(["env", "lean"])
        .arg(&file)
        .current_dir(root)
        .output();
    std::fs::remove_file(&file).expect("remove temporary Lean proof");
    result.expect("run lake env lean")
}

#[test]
fn rendered_lean_is_accepted_by_lean() {
    let output = lean_check("ok", &and_or_distrib::lean());
    assert!(
        output.status.success(),
        "Lean rejected the proof.\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn tampered_lean_is_refused() {
    let broken = and_or_distrib::lean().replace("(h).1", "(h).2");
    let output = lean_check("broken", &broken);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("type mismatch"));
}

#[test]
fn two_views_walk_the_same_steps_but_only_values_have_names() {
    use maph::claims::True;
    let proof = and_or_distrib::proof::<True, True, True>();
    let types = and_or_distrib::type_tree::<True, True, True>();
    let values = and_or_distrib::value_tree(&proof);
    assert!(types.contains("Cases ⊢ type"));
    assert!(types.contains("ChooseLeft") && types.contains("ChooseRight"));
    assert!(!types.contains("hq"));
    assert!(values.contains("left_name = \"hq\""));
    assert!(values.contains("name = \"hr\""));
    assert_ne!(types, values);
    let mut renamed = and_or_distrib::proof::<True, True, True>();
    renamed.left_name = "another_name";
    assert!(and_or_distrib::value_tree(&renamed).contains("left_name = \"another_name\""));
    assert_eq!(types, and_or_distrib::type_tree::<True, True, True>());
}

#[test]
fn both_walks_accept_a_different_renderer() {
    use and_or_distrib::Proof;
    use maph::claims::True;
    use maph::typed::{ProofView, Renderer};

    struct Count;
    impl Renderer for Count {
        type Output = usize;
        fn node(&mut self, _: &'static str, _: String, children: Vec<usize>) -> usize {
            1 + children.into_iter().sum::<usize>()
        }
    }

    let value = and_or_distrib::proof::<True, True, True>();
    assert_eq!(
        <Proof<True, True, True> as ProofView>::type_view(&mut Count),
        15
    );
    assert_eq!(value.value_view(&mut Count), 15);
}

#[test]
fn typed_proof_handles_both_cases() {
    use and_or_distrib::and_or_distrib;
    use maph::claims::{And, Or, True};

    type Q = True;
    type R = And<True, True>;
    let left: Or<And<True, Q>, And<True, R>> = and_or_distrib(And {
        left: True,
        right: Or::Left(True),
    });
    let right: Or<And<True, Q>, And<True, R>> = and_or_distrib(And {
        left: True,
        right: Or::Right(And {
            left: True,
            right: True,
        }),
    });
    assert!(matches!(left, Or::Left(_)));
    assert!(matches!(right, Or::Right(_)));
}
