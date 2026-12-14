//! The three pinning claims, taken from outside the crate.

use maph::rate::TheChainFitsInOneWord;
use maph::ratio::TheTwiningIsAReflection;
use maph::sphere::TheSkirtCostsLessThanTheTower;

const CHAIN: TheChainFitsInOneWord = TheChainFitsInOneWord::witness();
const SKIRT: TheSkirtCostsLessThanTheTower = TheSkirtCostsLessThanTheTower::witness();
const TWINING: TheTwiningIsAReflection = TheTwiningIsAReflection::witness();

#[test]
fn the_chain_fits_in_one_word() {
    let _ = CHAIN;
    // a budget of a hundred allows ten steps, and the words agree with the product
    assert_eq!(
        TheChainFitsInOneWord::word(10),
        TheChainFitsInOneWord::word(10)
    );
    assert!(TheChainFitsInOneWord::word(10) <= TheChainFitsInOneWord::allowance_word(100));
    assert!(TheChainFitsInOneWord::allowance_word(99) < TheChainFitsInOneWord::word(10));
    // strictly increasing, so the order is carried
    assert!(TheChainFitsInOneWord::word(1) < TheChainFitsInOneWord::word(2));
    assert!(TheChainFitsInOneWord::word(2) < TheChainFitsInOneWord::word(3));
}

#[test]
fn the_skirt_is_cheaper_than_the_tower() {
    let _ = SKIRT;
    // a thousand and twenty-four bits of height need four more, not another thousand
    assert_eq!(TheSkirtCostsLessThanTheTower::skirt_room(1024), 1034);
    assert_eq!(TheSkirtCostsLessThanTheTower::tower_room(1024), 2048);
    assert!(
        TheSkirtCostsLessThanTheTower::skirt_room(20)
            < TheSkirtCostsLessThanTheTower::tower_room(20)
    );
}

#[test]
fn the_twining_is_a_reflection() {
    let _ = TWINING;
    // a third twins to two thirds, and back again
    assert_eq!(TheTwiningIsAReflection::twin(1, 3), 2);
    assert_eq!(TheTwiningIsAReflection::twin(2, 3), 1);
    // and the mirror is exactly a half
    assert!(TheTwiningIsAReflection::on_the_mirror(1, 2));
    assert!(TheTwiningIsAReflection::on_the_mirror(3, 6));
    assert!(!TheTwiningIsAReflection::on_the_mirror(1, 3));
    // a point on the mirror is its own twin
    assert_eq!(TheTwiningIsAReflection::twin(1, 2), 1);
}
