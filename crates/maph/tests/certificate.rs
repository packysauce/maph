//! The facet certificate of a small rung: header counts and one block per class.

use maph::search::certificate::{certificate, certificate_of};
use maph::search::pivot::gift_wrap_classes;

#[test]
fn the_certificate_of_the_smallest_rung_names_every_class() {
    let text = certificate(2, 2, 2, 2);
    assert!(text.contains("maph facet certificate (2,2,2,2)"), "{text}");
    assert!(text.contains("vertices 16"), "{text}");
    let classes: Vec<&str> = text.lines().filter(|l| l.starts_with("class ")).collect();
    assert_eq!(classes.len(), 2, "expected 2 classes at (2,2,2,2):\n{text}");
    assert!(text.contains("closed under adjacency: yes"), "{text}");
    for (i, line) in classes.iter().enumerate() {
        assert!(line.contains(" ridges "), "{line}");
        assert!(!line.contains("unlisted"), "{line}");
        assert!(
            line.starts_with(&format!("class {i}: inequality [")),
            "{line}"
        );
        assert!(line.contains(" tight ["), "{line}");
    }
}

/// The certificate of (2,3,2,4): its classes, inequalities, tight vertices and adjacency closure.
#[test]
#[ignore = "ridge double descriptions per class; run explicitly"]
fn the_certificate_of_the_second_rung_closes() {
    let text = certificate(2, 3, 2, 4);
    assert!(text.contains("facet classes 9"), "{text}");
    assert!(text.contains("closed under adjacency: yes"), "{text}");
    assert!(!text.contains("unlisted"), "{text}");
    std::fs::write("/tmp/certificate_2324.txt", &text).ok();
}

/// The block-closure certificate builder agrees with the plain certificate on a small rung.
#[test]
fn the_block_closure_certificate_of_the_second_rung_closes() {
    let rays = gift_wrap_classes(2, 3, 2, 4);
    let text = certificate_of(2, 3, 2, 4, &rays);
    assert!(text.contains("closed under adjacency: yes"), "{text}");
    assert!(!text.contains("unlisted"), "{text}");
    assert!(text.contains("(block closure)"), "{text}");
}

/// The target certificate from the checkpoint class list: the positivity class line comes from the digit-block
/// closure, the other classes from their ridge DDs.
#[test]
#[ignore = "ridge DDs of the 33 other classes at (2,4,2,4); run explicitly"]
fn the_target_certificate_closes_from_the_checkpoint_class_list() {
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let rays: Vec<Vec<i128>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 49)
        .map(|l| {
            l.split_whitespace()
                .map(|x| x.parse::<i128>().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(rays.len(), 34);
    let out = certificate_of(2, 4, 2, 4, &rays);
    std::fs::write("/tmp/certificate_2424.txt", &out).ok();
    assert!(out.contains("closed under adjacency: yes"), "{out}");
    assert!(!out.contains("unlisted"), "{out}");
}
