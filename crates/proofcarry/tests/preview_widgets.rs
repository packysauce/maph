//! The widget is chosen by the topology: a circle, an interval, a line, or a symbol.

use proofcarry::preview::{
    QUANTITIES, Quantity, TheTopologyChoosesTheWidget, Widget, admits, widget_for,
};

const TOPOLOGY: TheTopologyChoosesTheWidget = TheTopologyChoosesTheWidget::witness();

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = TOPOLOGY;
}

#[test]
fn every_quantity_has_a_widget_and_admits_it() {
    for quantity in QUANTITIES {
        let widget = widget_for(quantity).unwrap_or_else(|| panic!("{quantity:?} has no widget"));
        assert!(admits(quantity, widget), "{quantity:?} refused {widget:?}");
    }
}

#[test]
fn the_wrapping_question_is_what_separates_a_dial_from_a_slider() {
    let wrapping: Vec<Widget> = Widget::ALL.iter().copied().filter(|w| w.wraps()).collect();
    assert_eq!(wrapping, vec![Widget::Dial], "exactly one widget wraps");
    for quantity in QUANTITIES {
        let by_wrap = admits(quantity, Widget::Dial);
        let by_slider = admits(quantity, Widget::Slider);
        if by_wrap {
            // only a wrapping quantity may take the dial
            assert!(
                quantity == Quantity::Angle,
                "{quantity:?} took the dial but is not a circle"
            );
        }
        if by_slider {
            assert!(
                !widget_for(quantity).map(|w| w.wraps()).unwrap_or(false),
                "{quantity:?} took both a dial and a slider"
            );
        }
    }
}

#[test]
fn a_symbol_admits_only_the_chooser() {
    for widget in Widget::ALL {
        assert_eq!(
            admits(Quantity::Symbol, widget),
            widget.chooses(),
            "a symbol and {widget:?} disagreed about whether it is a magnitude"
        );
    }
}

#[test]
fn no_numeric_quantity_admits_the_dropdown() {
    for quantity in QUANTITIES {
        if quantity == Quantity::Symbol {
            continue;
        }
        assert!(
            !admits(quantity, Widget::Dropdown),
            "{quantity:?} was offered a dropdown, which measures nothing"
        );
    }
}

#[test]
fn the_units_widgets_only_go_to_their_own_quantity() {
    // kelvin is temperature, nanometres is wavelength; swapping them is the units bug that still type-checks
    assert!(admits(Quantity::Temperature, Widget::Kelvin));
    assert!(!admits(Quantity::Temperature, Widget::Nanometres));
    assert!(admits(Quantity::Wavelength, Widget::Nanometres));
    assert!(!admits(Quantity::Wavelength, Widget::Kelvin));
}
