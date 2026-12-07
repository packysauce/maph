//! A citation, as a value the registry can carry and a tool can render.
//!
//! The crate has always named its sources in prose -- `Rule::status` carries "Madhava of Sangamagrama (c. 1400);
//! Leibniz (1674)", and doc comments say "Gauss (1832)" in passing. Prose is not queryable: nothing can ask which
//! claims rest on a nineteenth-century source, or print every claim with no source at all.
//!
//! So a citation is a **type** with four fields and two renderings. It is deliberately not a formatted string: a
//! formatted string cannot be re-styled, filtered by year, or checked for a missing author, and every one of those is
//! a question somebody will ask of a table of claims.

/// Who wrote it, when, what it is called, and where it appeared.
///
/// The four fields are the minimum that makes a reference checkable. `venue` is allowed to be empty -- a letter, a
/// lecture, or a result everybody attributes to a name with no publication behind it -- and `authors`/`year`/`title`
/// are not, because a citation missing any of those three cannot be looked up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Citation {
    /// The author or authors, as a reader would find them: `"Gauss, C. F."`, `"Chowla, S. & Selberg, A."`.
    pub authors: &'static str,
    /// The year of the work, as a string, so `"c. 1400"` and `"1837"` can sit in the same column.
    pub year: &'static str,
    /// The title.
    pub title: &'static str,
    /// Where it appeared. Empty when the work has no venue worth naming.
    pub venue: &'static str,
}

impl Citation {
    /// Build one. `const` so it can live in a `submit!` without a lazy static.
    pub const fn new(
        authors: &'static str,
        year: &'static str,
        title: &'static str,
        venue: &'static str,
    ) -> Self {
        Self {
            authors,
            year,
            title,
            venue,
        }
    }

    /// Every field, in declaration order, for a table.
    pub const fn fields(&self) -> [&'static str; 4] {
        [self.authors, self.year, self.title, self.venue]
    }

    /// APA-ish: `Authors (Year). Title. Venue.`
    #[cfg(feature = "std")]
    pub fn apa(&self) -> String {
        let mut out = format!("{} ({}). {}.", self.authors, self.year, self.title);
        if !self.venue.is_empty() {
            out.push(' ');
            out.push_str(self.venue);
            out.push('.');
        }
        out
    }

    /// MLA-ish: `Authors. "Title." Venue, Year.`
    #[cfg(feature = "std")]
    pub fn mla(&self) -> String {
        let mut out = format!("{}. \"{}.\"", self.authors, self.title);
        if !self.venue.is_empty() {
            out.push(' ');
            out.push_str(self.venue);
            out.push(',');
        }
        out.push(' ');
        out.push_str(self.year);
        out.push('.');
        out
    }

    /// A citation missing one of the three fields that make it checkable.
    ///
    /// `venue` is excluded on purpose: plenty of results are attributed to a person with no publication behind them,
    /// and demanding a journal would invite a fancier lie.
    pub const fn missing(&self) -> Option<&'static str> {
        if self.authors.is_empty() {
            return Some("authors");
        }
        if self.year.is_empty() {
            return Some("year");
        }
        if self.title.is_empty() {
            return Some("title");
        }
        None
    }
}
