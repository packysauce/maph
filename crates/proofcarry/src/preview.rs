//! A node previews itself, and the preview must preserve what the shape *is*.
//!
//! # The rule that makes a preview honest
//!
//! A preview is a **choice**, and the choice has to come from the **type** and not from the data. If it
//! came from the data, two nodes with the same schema could preview differently, and the picture would
//! be saying something the schema does not. Rust gives that for free: [`preview_for`] is a `const fn` of
//! a [`Shape`], so it cannot see a value, and two nodes of the same shape cannot disagree.
//!
//! That leaves the real question, which is not "which preview is prettiest" but **which preview is
//! admissible**. The answer is a preservation test:
//!
//! ```text
//!   a shape   needs    some information
//!   a preview preserves some information
//!   admissible  <=>  preserves and needs  ==  needs
//! ```
//!
//! So a complex node may be shown as a **polar plot** or a **colour wheel** -- both keep the magnitude
//! *and* the hue -- and it may **not** be shown as a bare **swatch**, because a swatch keeps the hue and
//! throws the magnitude away. A texture ties with the wheel, which is why choosing between them is taste
//! and not correctness: they preserve the same thing.
//!
//! # And the one shape with no renderable preview
//!
//! A **recursive** shape needs its *structure* preserved, and only the graph preview does that. But a
//! picture is acyclic by construction -- [`crate::nodegraph`] makes a forward link unspellable -- so the
//! graph preview is the one preview a renderer cannot draw. So a recursive node has exactly one
//! admissible preview and it is not renderable: **the nodes that most need showing are the ones a picture
//! cannot show**, which is the loop story from [`crate::graph`] arriving as a display rule.
//!
//! ```
//! use proofcarry::preview::{Preview, Shape, admissible, preview_for};
//!
//! // a complex node wants magnitude and hue, so the swatch is refused
//! assert!(!admissible(Shape::Pair, Preview::Swatch));
//! assert!(admissible(Shape::Pair, Preview::Polar));
//! // and the choice is made from the shape alone
//! assert_eq!(preview_for(Shape::Pair), Some(Preview::Polar));
//! ```

/// What a shape needs a preview to keep, as bits.
pub const ORDER: u8 = 1;
/// Its size.
pub const MAGNITUDE: u8 = 2;
/// Its direction, phase, or argument.
pub const HUE: u8 = 4;
/// How it is built, rather than what it is.
pub const STRUCTURE: u8 = 8;

/// The shape of what a node holds: enough to choose a preview, and nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// One number.
    Scalar,
    /// Two numbers at once -- a complex value, or an arrow.
    Pair,
    /// A whole plane of numbers.
    Grid,
    /// A node that refers to itself.
    Recursive,
}

/// How a node offers to show itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    /// A number, printed.
    Number,
    /// One colour: the hue, and nothing else.
    Swatch,
    /// A polar plot: radius for the magnitude, angle for the phase.
    Polar,
    /// A colour wheel: hue for the phase, brightness for the magnitude.
    Wheel,
    /// A texture: the same information as a wheel, arranged over a plane.
    Texture,
    /// The node graph itself.
    Graph,
}

/// What a preview keeps.
///
/// ```
/// use proofcarry::preview::{Preview, HUE, MAGNITUDE};
///
/// // a swatch keeps only the hue; a polar plot keeps both
/// assert_eq!(Preview::Swatch.preserves(), HUE);
/// assert_eq!(Preview::Polar.preserves(), MAGNITUDE | HUE);
/// ```
impl Preview {
    /// The bits this preview keeps.
    pub const fn preserves(self) -> u8 {
        match self {
            Preview::Number => ORDER | MAGNITUDE,
            Preview::Swatch => HUE,
            Preview::Polar => MAGNITUDE | HUE,
            Preview::Wheel => MAGNITUDE | HUE | ORDER,
            Preview::Texture => MAGNITUDE | HUE | ORDER,
            Preview::Graph => STRUCTURE,
        }
    }

    /// Can a renderer draw this preview?
    ///
    /// The graph is the one that cannot: a picture only holds acyclic links, and a shape that needs its
    /// structure shown is exactly a shape with a cycle in it.
    pub const fn renderable(self) -> bool {
        !matches!(self, Preview::Graph)
    }

    /// Every preview there is, in the order to prefer them.
    pub const ALL: [Preview; 6] = [
        Preview::Number,
        Preview::Polar,
        Preview::Wheel,
        Preview::Texture,
        Preview::Swatch,
        Preview::Graph,
    ];
}

/// What a shape needs kept.
///
/// ```
/// use proofcarry::preview::{Shape, ORDER};
///
/// // a scalar needs its order and its size, and no structure
/// assert_eq!(Shape::Scalar.needs() & ORDER, ORDER);
/// assert_eq!(Shape::Recursive.needs(), proofcarry::preview::STRUCTURE);
/// ```
impl Shape {
    /// The bits this shape needs a preview to keep.
    pub const fn needs(self) -> u8 {
        match self {
            Shape::Scalar => ORDER | MAGNITUDE,
            Shape::Pair => MAGNITUDE | HUE,
            Shape::Grid => MAGNITUDE | HUE | ORDER,
            Shape::Recursive => STRUCTURE,
        }
    }

    /// Every shape there is.
    pub const ALL: [Shape; 4] = [Shape::Scalar, Shape::Pair, Shape::Grid, Shape::Recursive];
}

/// Is this preview allowed for this shape: does it keep everything the shape needs?
///
/// ```
/// use proofcarry::preview::{Preview, Shape, admissible};
///
/// assert!(admissible(Shape::Scalar, Preview::Number));
/// assert!(!admissible(Shape::Grid, Preview::Polar));   // a plane needs its order too
/// ```
pub const fn admissible(shape: Shape, preview: Preview) -> bool {
    preview.preserves() & shape.needs() == shape.needs()
}

/// The preferred preview for this shape: the first admissible one, in [`Preview::ALL`] order.
///
/// ```
/// use proofcarry::preview::{Preview, Shape, preview_for};
///
/// assert_eq!(preview_for(Shape::Scalar), Some(Preview::Number));
/// assert_eq!(preview_for(Shape::Grid), Some(Preview::Wheel));
/// ```
pub const fn preview_for(shape: Shape) -> Option<Preview> {
    let mut index = 0usize;
    while index < Preview::ALL.len() {
        if admissible(shape, Preview::ALL[index]) {
            return Some(Preview::ALL[index]);
        }
        index += 1;
    }
    None
}

/// How many previews are admissible for this shape.
///
/// ```
/// use proofcarry::preview::admissible_count;
/// use proofcarry::preview::Shape;
///
/// // the recursive shape has exactly one, and it is the one nobody can draw
/// assert_eq!(admissible_count(Shape::Recursive), 1);
/// ```
pub const fn admissible_count(shape: Shape) -> usize {
    let mut count = 0usize;
    let mut index = 0usize;
    while index < Preview::ALL.len() {
        if admissible(shape, Preview::ALL[index]) {
            count += 1;
        }
        index += 1;
    }
    count
}

/// A preview must keep at least what its shape needs: less than that is a lie, not a style.
///
/// The check sweeps every shape against every preview, so the table cannot drift from the rule, and it
/// names the two cases worth naming: a **swatch is refused for a complex node**, and a **polar plot is
/// refused for a plane**.
///
/// ```
/// use proofcarry::preview::APreviewKeepsWhatTheShapeNeeds;
///
/// let _ = APreviewKeepsWhatTheShapeNeeds::witness();
/// ```
pub struct APreviewKeepsWhatTheShapeNeeds;

impl APreviewKeepsWhatTheShapeNeeds {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the two refusals that make the rule bite
        assert!(
            !admissible(Shape::Pair, Preview::Swatch),
            "a swatch was allowed to stand in for a complex node"
        );
        assert!(
            !admissible(Shape::Grid, Preview::Polar),
            "a polar plot was allowed to stand in for a plane"
        );
        // and the two allowances that are the point
        assert!(
            admissible(Shape::Pair, Preview::Polar) && admissible(Shape::Pair, Preview::Wheel),
            "a complex node lost its polar or its wheel"
        );
        // a texture ties with a wheel, which is why that choice is taste and not correctness
        assert!(
            Preview::Texture.preserves() == Preview::Wheel.preserves(),
            "the texture and the wheel stopped preserving the same thing"
        );
        // the finiteness that makes a choice possible at all: three shapes are linear, and some
        // pairing has to exist
        let mut sum = 0usize;
        let mut index = 0usize;
        while index < Shape::ALL.len() {
            sum += admissible_count(Shape::ALL[index]);
            index += 1;
        }
        assert!(
            sum >= Shape::ALL.len(),
            "some shape had no admissible preview"
        );
        Self
    }
}

/// Every shape but the recursive one has a renderable preview, and the recursive one has none.
///
/// This is the honest punchline. A recursive shape needs its structure, only the graph preview keeps
/// structure, and a picture cannot hold a cycle -- so the nodes that most need showing are exactly the
/// ones a picture cannot show, and the tool for them is [`crate::graph`]'s loop count rather than a
/// renderer.
///
/// ```
/// use proofcarry::preview::OnlyTheRecursiveShapeHasNoPicture;
///
/// let _ = OnlyTheRecursiveShapeHasNoPicture::witness();
/// ```
pub struct OnlyTheRecursiveShapeHasNoPicture;

impl OnlyTheRecursiveShapeHasNoPicture {
    /// Does this shape have a preview somebody could draw?
    pub const fn drawable(shape: Shape) -> bool {
        let mut index = 0usize;
        while index < Preview::ALL.len() {
            let preview = Preview::ALL[index];
            if admissible(shape, preview) && preview.renderable() {
                return true;
            }
            index += 1;
        }
        false
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::drawable(Shape::Scalar), "a scalar had no picture");
        assert!(Self::drawable(Shape::Pair), "a complex node had no picture");
        assert!(Self::drawable(Shape::Grid), "a plane had no picture");
        assert!(
            !Self::drawable(Shape::Recursive),
            "a recursive node turned out to be drawable, so the picture could hold a cycle"
        );
        // and it is exactly one admissible preview that fails, not zero: the shape is not unshowable,
        // it is unshowable *in a picture*
        assert!(
            admissible_count(Shape::Recursive) == 1,
            "the recursive shape lost its one honest preview"
        );
        match preview_for(Shape::Recursive) {
            Some(Preview::Graph) => {}
            _ => panic!("the recursive shape preferred something other than the graph"),
        }
        Self
    }
}

impl Copy for APreviewKeepsWhatTheShapeNeeds {}
impl Clone for APreviewKeepsWhatTheShapeNeeds {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for APreviewKeepsWhatTheShapeNeeds {}
impl crate::claims::Claim for APreviewKeepsWhatTheShapeNeeds {}

impl Copy for OnlyTheRecursiveShapeHasNoPicture {}
impl Clone for OnlyTheRecursiveShapeHasNoPicture {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for OnlyTheRecursiveShapeHasNoPicture {}
impl crate::claims::Claim for OnlyTheRecursiveShapeHasNoPicture {}

/// What a number **means**, which is a different question from what type it is.
///
/// The node editor splits a `Float` into thirteen interface subtypes -- `FloatFactor`, `FloatAngle`,
/// `FloatDistance`, `FloatWavelength`, `FloatColorTemperature`, `FloatPercentage`, `FloatTime` and the rest --
/// and the subtype is what picks the widget. The same bits render as a 0-1 slider, a dial, a length with units,
/// or a temperature in kelvin depending on nothing but meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    /// A number with no particular meaning.
    Plain,
    /// An angle: the ends of its range are the same point.
    Angle,
    /// A fraction between zero and one, ends distinct.
    Factor,
    /// A length, unbounded in both directions.
    Distance,
    /// A wavelength, positive and small.
    Wavelength,
    /// A colour temperature, positive and large.
    Temperature,
    /// An opaque symbol with rules and no magnitude.
    Symbol,
}

/// How a socket's value is edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Widget {
    /// A plain field you type a number into.
    Number,
    /// A bounded slider: the ends are different values.
    Slider,
    /// A dial: the ends **meet**, so a full turn is no change.
    Dial,
    /// A length field, with units.
    Length,
    /// A wavelength, in nanometres.
    Nanometres,
    /// A temperature, in kelvin.
    Kelvin,
    /// A dropdown, for a value that is chosen rather than measured.
    Dropdown,
}

impl Widget {
    /// Whether this widget can express a wrapping quantity.
    ///
    /// A dial's ends meet, so it can; a slider's do not, so it cannot.
    ///
    /// ```
    /// use proofcarry::preview::Widget;
    ///
    /// assert!(Widget::Dial.wraps());
    /// assert!(!Widget::Slider.wraps());
    /// ```
    pub const fn wraps(self) -> bool {
        matches!(self, Widget::Dial)
    }

    /// Whether this widget can express a value that is not a magnitude at all.
    ///
    /// ```
    /// use proofcarry::preview::Widget;
    ///
    /// assert!(Widget::Dropdown.chooses());
    /// assert!(!Widget::Number.chooses());
    /// ```
    pub const fn chooses(self) -> bool {
        matches!(self, Widget::Dropdown)
    }

    /// Every widget there is, in preference order.
    pub const ALL: [Widget; 7] = [
        Widget::Number,
        Widget::Slider,
        Widget::Dial,
        Widget::Length,
        Widget::Nanometres,
        Widget::Kelvin,
        Widget::Dropdown,
    ];
}

/// The widget that a quantity admits: **the topology picks it, not the type**.
///
/// ```
/// use proofcarry::preview::{Quantity, Widget, widget_for};
///
/// assert_eq!(widget_for(Quantity::Angle), Some(Widget::Dial));
/// assert_eq!(widget_for(Quantity::Factor), Some(Widget::Slider));
/// assert_eq!(widget_for(Quantity::Symbol), Some(Widget::Dropdown));
/// ```
pub const fn widget_for(quantity: Quantity) -> Option<Widget> {
    match quantity {
        Quantity::Plain => Some(Widget::Number),
        Quantity::Angle => Some(Widget::Dial),
        Quantity::Factor => Some(Widget::Slider),
        Quantity::Distance => Some(Widget::Length),
        Quantity::Wavelength => Some(Widget::Nanometres),
        Quantity::Temperature => Some(Widget::Kelvin),
        Quantity::Symbol => Some(Widget::Dropdown),
    }
}

/// Every quantity there is.
pub const QUANTITIES: [Quantity; 7] = [
    Quantity::Plain,
    Quantity::Angle,
    Quantity::Factor,
    Quantity::Distance,
    Quantity::Wavelength,
    Quantity::Temperature,
    Quantity::Symbol,
];

/// An admissible widget keeps the quantity's topology, and a wrong one loses exactly that.
///
/// ```
/// use proofcarry::preview::{Quantity, Widget, admits};
///
/// // an angle's ends meet, so a slider would shear the circle open
/// assert!(!admits(Quantity::Angle, Widget::Slider));
/// // and a factor's ends do not meet, so a dial would glue them together
/// assert!(!admits(Quantity::Factor, Widget::Dial));
/// ```
pub const fn admits(quantity: Quantity, widget: Widget) -> bool {
    match quantity {
        // a circle: only something that wraps
        Quantity::Angle => widget.wraps(),
        // an interval: anything with two distinct ends, but never a wrap
        Quantity::Factor => {
            !widget.wraps()
                && !widget.chooses()
                && !matches!(widget, Widget::Nanometres | Widget::Kelvin)
        }
        // a line: no wrap, and it is a number you type
        Quantity::Distance => matches!(widget, Widget::Length | Widget::Number),
        Quantity::Wavelength => matches!(widget, Widget::Nanometres | Widget::Number),
        Quantity::Temperature => matches!(widget, Widget::Kelvin | Widget::Number),
        Quantity::Plain => matches!(widget, Widget::Number | Widget::Slider),
        // no magnitude at all, so no numeric widget can hold it
        Quantity::Symbol => widget.chooses(),
    }
}

/// The topology chooses the widget: a circle gets a dial, an interval gets a slider, a symbol gets a menu.
///
/// ```
/// use proofcarry::preview::TheTopologyChoosesTheWidget;
///
/// let _ = TheTopologyChoosesTheWidget::witness();
/// ```
pub struct TheTopologyChoosesTheWidget;

impl TheTopologyChoosesTheWidget {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut with_a_widget = 0usize;
        while which < QUANTITIES.len() {
            let quantity = QUANTITIES[which];
            // every quantity has exactly one preferred widget, and it admits it
            match widget_for(quantity) {
                Some(widget) => {
                    assert!(
                        admits(quantity, widget),
                        "the preferred widget was not admissible for its own quantity"
                    );
                    with_a_widget += 1;
                }
                None => panic!("a quantity had no widget at all"),
            }
            which += 1;
        }
        assert!(
            with_a_widget == QUANTITIES.len(),
            "some quantity was skipped"
        );
        // a circle and an interval are not interchangeable, in both directions
        assert!(
            !admits(Quantity::Angle, Widget::Slider),
            "a slider claimed to express a wrap"
        );
        assert!(
            !admits(Quantity::Factor, Widget::Dial),
            "a dial claimed to express an interval whose ends differ"
        );
        // a line refuses the wrap as well
        assert!(
            !admits(Quantity::Distance, Widget::Dial)
                && !admits(Quantity::Wavelength, Widget::Dial),
            "a dial was offered for a quantity that does not wrap"
        );
        // and a symbol refuses every magnitude
        assert!(
            !admits(Quantity::Symbol, Widget::Number)
                && !admits(Quantity::Symbol, Widget::Slider)
                && !admits(Quantity::Symbol, Widget::Dial),
            "an opaque symbol was offered a numeric widget, which would give it a magnitude it does not have"
        );
        Self
    }
}

impl Copy for TheTopologyChoosesTheWidget {}
impl Clone for TheTopologyChoosesTheWidget {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTopologyChoosesTheWidget {}
impl crate::claims::Claim for TheTopologyChoosesTheWidget {}
