//! One body, one walker, a table per dialect.
//!
//! The Rust-subset visitor used to exist once per shader target (`glsl.rs` and `wgsl.rs` each had their own
//! `Body`), differing only in spelling: type names, the shape of a local declaration, the header of a counted
//! loop, the signature. The walker here is the one copy; a dialect is a [`Spelling`] impl of tables and three
//! formatting functions.
//!
//! Everything outside the subset is a **compile error naming the construct**, as before. The message prefix is
//! the dialect's [`Spelling::NAME`].

/// The dialect table: everything the walker needs that is spelling rather than structure.
pub(crate) trait Spelling {
    /// The name a refusal prints.
    const NAME: &'static str;
    /// Whether the target has a real `while`.
    const HAS_WHILE: bool;
    /// The ceiling a `while` is rendered with when the target has none.
    const DEFAULT_CEILING: u32;

    /// The target's spelling of a Rust type.
    fn ty(ty: &syn::Type) -> Result<String, syn::Error>;
    /// A binary operator as the target writes it.
    fn binop(op: &syn::BinOp) -> Result<&'static str, syn::Error>;
    /// A prefix operator as the target writes it.
    fn unop(op: &syn::UnOp) -> Result<&'static str, syn::Error>;
    /// A literal as the target writes it.
    fn literal(lit: &syn::Lit) -> Result<String, syn::Error>;
    /// The target's name for a call the body makes.
    fn call_name(name: &str) -> String;
    /// One local declaration (mutable as Rust marked it).
    fn local(mutable: bool, ty: &str, name: &str, value: &str) -> String;
    /// One parameter declaration, in the dialect's own order (`ty name` or `name: ty`).
    fn parameter(name: &str, ty: &str) -> String;
    /// A local whose type is a fixed-size array, filled with `count` copies of `value`.
    fn local_array(element: &str, length: &str, name: &str, value: &str, count: usize) -> String {
        let values: Vec<&str> = core::iter::repeat_n(value, count).collect();
        format!("{element} {name}[{length}] = {{ {} }};", values.join(", "))
    }
    /// A parameter whose type is a fixed-size array (`&[T; N]` by value in the body).
    fn array_parameter(name: &str, element: &str, length: &str) -> String {
        format!("{element} {name}[{length}]")
    }
    /// A parameter whose type is a slice (`&[T]`): a pointer; the length is the caller's business (a C array
    /// parameter decays to a pointer anyway, so a slice needs no folded product in its type).
    fn slice_parameter(name: &str, element: &str) -> String {
        format!("{element}* {name}")
    }
    /// The header of a counted `for` loop, up to and including the opening brace.
    fn for_header(counter: &str, start: &str, comparison: &str, end: &str) -> String;
    /// The opening line of a function, up to and including the opening brace; `parameters` are ready
    /// declarations ([`Spelling::parameter`] or [`Spelling::array_parameter`]).
    fn signature(name: &str, parameters: &[String], returns: Option<&str>) -> String;
}

/// The writer: a Rust body walked into one dialect's source, one statement at a time.
pub(crate) struct Body<S: Spelling> {
    pub(crate) indent: usize,
    pub(crate) out: String,
    /// Const generic parameters folded to the value the attribute gives them, spelled as a literal in the
    /// emitted text.
    pub(crate) consts: Vec<(String, String)>,
    /// The ceiling a `while` is rendered with when the dialect has no `while`, and a counter so nested loops do
    /// not share a name.
    pub(crate) ceiling: u32,
    pub(crate) loops: usize,
    /// Fixed-array parameters: (name, element type, length) so `for x in name.iter()` can be
    /// lowered to an index loop without asking the caller for a length.
    pub(crate) arrays: Vec<(String, String, String)>,
    /// Iterator-typed parameters: (name, item type) from `I: Iterator<Item = T>`.
    pub(crate) iterators: Vec<(String, String)>,
    pub(crate) marker: core::marker::PhantomData<S>,
}

impl<S: Spelling> Body<S> {
    pub(crate) fn new(ceiling: Option<u32>) -> Self {
        Body {
            indent: 1,
            out: String::new(),
            consts: Vec::new(),
            ceiling: ceiling.unwrap_or(S::DEFAULT_CEILING),
            loops: 0,
            arrays: Vec::new(),
            iterators: Vec::new(),
            marker: core::marker::PhantomData,
        }
    }

    fn line(&mut self, text: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// The type an untyped local takes from its initialiser: an integer literal whose suffix names a Rust
    /// integer type (`0i64` is a `long`). Anything else has no inferred type to spell.
    fn suffixed_type(&self, expression: &syn::Expr) -> Option<syn::Type> {
        if let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(value),
            ..
        }) = expression
        {
            let suffix = value.suffix();
            if !suffix.is_empty() {
                return syn::parse_str::<syn::Type>(suffix).ok();
            }
        }
        None
    }

    /// An array length: a literal, or a const generic parameter folded to its value (and simple sums and
    /// products of those, so `[u64; RAYS * DIM]` is one flat buffer).
    fn array_length(&self, length: &syn::Expr) -> Result<String, syn::Error> {
        fold_length(length, &self.consts, S::NAME)
    }

    pub(crate) fn block(&mut self, block: &syn::Block) -> Result<(), syn::Error> {
        let count = block.stmts.len();
        for (index, statement) in block.stmts.iter().enumerate() {
            self.statement(statement, index + 1 == count)?;
        }
        Ok(())
    }

    fn statement(&mut self, statement: &syn::Stmt, last: bool) -> Result<(), syn::Error> {
        match statement {
            syn::Stmt::Local(local) => {
                // syn 3 keeps `let x: f32 = ...` as a typed *pattern*; the annotation is required, because the
                // target has no inferred locals and the token stream does not carry a type anywhere else.
                let Some(init) = &local.init else {
                    return Err(syn::Error::new_spanned(
                        &local.pat,
                        format!("a {} local needs a value", S::NAME),
                    ));
                };
                let (pattern, ty) = match &local.pat {
                    syn::Pat::Type(typed) => match &*typed.pat {
                        syn::Pat::Ident(pattern) => (pattern, (*typed.ty).clone()),
                        other => {
                            return Err(syn::Error::new_spanned(
                                other,
                                format!("a {} local must name one variable", S::NAME),
                            ));
                        }
                    },
                    // `let mut total = 0i64;`: the suffix names the type; the emitted text must still be typed
                    syn::Pat::Ident(pattern) => {
                        let Some(ty) = self.suffixed_type(&init.expr) else {
                            return Err(syn::Error::new_spanned(
                                pattern,
                                format!(
                                    "a {} local needs a type annotation or a suffixed literal: `let x: f32 = ...`",
                                    S::NAME
                                ),
                            ));
                        };
                        (pattern, ty)
                    }
                    other => {
                        return Err(syn::Error::new_spanned(
                            other,
                            format!(
                                "a {} local needs a type annotation: `let x: f32 = ...`",
                                S::NAME
                            ),
                        ));
                    }
                };
                let name = pattern.ident.to_string();
                // a fixed-size array local: `[0u64; 4]` is a repeat, filled here
                if let Some(array) = array_of(&ty) {
                    let element = S::ty(&array.elem)?;
                    let length = self.array_length(&array.len)?;
                    if let syn::Expr::Repeat(repeat) = &*init.expr {
                        let value = self.expression(&repeat.expr)?;
                        match length.parse::<usize>() {
                            Ok(count) => {
                                let line = S::local_array(&element, &length, &name, &value, count);
                                self.line(&line);
                            }
                            Err(_) => {
                                // a symbolic length (`{{DIM}}`): only a zero repeat has a language
                                // shorthand (`= {}`), which both MSL and CUDA accept
                                if value != "0" {
                                    return Err(syn::Error::new_spanned(
                                        &repeat.expr,
                                        format!(
                                            "a {} array repeat with a symbolic length must repeat zero",
                                            S::NAME
                                        ),
                                    ));
                                }
                                let line = format!("{element} {name}[{length}] = {{}};");
                                self.line(&line);
                            }
                        }
                        return Ok(());
                    }
                    return Err(syn::Error::new_spanned(
                        &init.expr,
                        format!(
                            "a {} array local is written as a repeat: `[0u64; n]`",
                            S::NAME
                        ),
                    ));
                }
                let ty = S::ty(&ty)?;
                let value = self.expression(&init.expr)?;
                let line = S::local(pattern.mutability.is_some(), &ty, &name, &value);
                self.line(&line);
                Ok(())
            }
            syn::Stmt::Expr(expression, _) => self.expression_statement(expression, last),
            syn::Stmt::Item(item) => Err(syn::Error::new_spanned(
                item,
                format!("a {} body holds no nested items", S::NAME),
            )),
            syn::Stmt::Macro(mac) => Err(syn::Error::new_spanned(
                mac,
                format!("{} cannot render a macro in a body", S::NAME),
            )),
        }
    }

    fn expression_statement(
        &mut self,
        expression: &syn::Expr,
        last: bool,
    ) -> Result<(), syn::Error> {
        match expression {
            syn::Expr::If(it) => self.if_statement(it),
            syn::Expr::While(it) => self.while_statement(it),
            syn::Expr::ForLoop(it) => self.for_statement(it),
            syn::Expr::Assign(it) => {
                let left = self.expression(&it.left)?;
                let right = self.expression(&it.right)?;
                self.line(&format!("{left} = {right};"));
                Ok(())
            }
            // `total += x`, `mask[i] |= ...`: the assign-operator family, written as it reads
            syn::Expr::Binary(binary) => {
                let Some(op) = assign_operator(&binary.op) else {
                    let value = self.expression(expression)?;
                    return if last {
                        self.line(&format!("return {value};"));
                        Ok(())
                    } else {
                        self.line(&format!("{value};"));
                        Ok(())
                    };
                };
                let left = self.expression(&binary.left)?;
                let right = self.expression(&binary.right)?;
                self.line(&format!("{left} {op}= {right};"));
                Ok(())
            }
            syn::Expr::Break(_) => {
                self.line("break;");
                Ok(())
            }
            syn::Expr::Continue(_) => {
                self.line("continue;");
                Ok(())
            }
            syn::Expr::Return(it) => {
                let value = match &it.expr {
                    Some(value) => format!(" {}", self.expression(value)?),
                    None => String::new(),
                };
                self.line(&format!("return{value};"));
                Ok(())
            }
            other => {
                let value = self.expression(other)?;
                if last {
                    self.line(&format!("return {value};"));
                } else {
                    self.line(&format!("{value};"));
                }
                Ok(())
            }
        }
    }

    fn if_statement(&mut self, it: &syn::ExprIf) -> Result<(), syn::Error> {
        let condition = self.expression(&it.cond)?;
        self.line(&format!("if ({condition}) {{"));
        self.indent += 1;
        self.block(&it.then_branch)?;
        self.indent -= 1;
        match &it.else_branch {
            Some((_, alternative)) => match &**alternative {
                syn::Expr::If(nested) => {
                    self.line("} else {");
                    self.indent += 1;
                    self.if_statement(nested)?;
                    self.indent -= 1;
                    self.line("}");
                }
                syn::Expr::Block(block) => {
                    self.line("} else {");
                    self.indent += 1;
                    self.block(&block.block)?;
                    self.indent -= 1;
                    self.line("}");
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        format!("{} only knows `else if` and `else {{ }}`", S::NAME),
                    ));
                }
            },
            None => self.line("}"),
        }
        Ok(())
    }

    fn for_statement(&mut self, it: &syn::ExprForLoop) -> Result<(), syn::Error> {
        let syn::Pat::Ident(pattern) = &*it.pat else {
            return Err(syn::Error::new_spanned(
                &it.pat,
                format!("a {} loop must name one counter", S::NAME),
            ));
        };
        // Structural iterator over a fixed-array parameter: `for x in arr.iter()` or `for x in arr`.
        let iter_receiver = match &*it.expr {
            syn::Expr::MethodCall(mc) if mc.method == "iter" => Some(&*mc.receiver),
            syn::Expr::Path(_) => Some(&*it.expr),
            _ => None,
        };
        if let Some(syn::Expr::Path(path)) = iter_receiver {
            if let Some(ident) = path.path.get_ident() {
                let recv = ident.to_string();
                if let Some((_, elem, len)) = self
                    .arrays
                    .iter()
                    .find(|(name, _, _)| *name == recv)
                    .cloned()
                {
                    let index = self.loops;
                    self.loops += 1;
                    let counter = format!("_i{index}");
                    let header = S::for_header(&counter, "0", "<", &len);
                    self.line(&header);
                    self.indent += 1;
                    let value = format!("{recv}[{counter}]");
                    let bind = S::local(false, &elem, &pattern.ident.to_string(), &value);
                    self.line(&bind);
                    self.block(&it.body)?;
                    self.indent -= 1;
                    self.line("}");
                    return Ok(());
                }
                if let Some((_, item)) = self
                    .iterators
                    .iter()
                    .find(|(name, _)| *name == recv)
                    .cloned()
                {
                    let bind = S::local(true, &item, &pattern.ident.to_string(), "0");
                    self.line(&bind);
                    let next = S::call_name("next");
                    self.line(&format!(
                        "while ({next}({recv}, &mut {})) {{",
                        pattern.ident
                    ));
                    self.indent += 1;
                    self.block(&it.body)?;
                    self.indent -= 1;
                    self.line("}");
                    return Ok(());
                }
            }
        }
        let syn::Expr::Range(range) = &*it.expr else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                format!("a {} loop must be over `0..n` or `0..=n`", S::NAME),
            ));
        };
        let start = match &range.start {
            Some(start) => self.expression(start)?,
            None => "0".to_string(),
        };
        let Some(end) = &range.end else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                format!("a {} loop needs an end", S::NAME),
            ));
        };
        let end = self.expression(end)?;
        let comparison = match range.limits {
            syn::RangeLimits::Closed(_) => "<=",
            syn::RangeLimits::HalfOpen(_) => "<",
        };
        let counter = pattern.ident.to_string();
        let header = S::for_header(&counter, &start, comparison, &end);
        self.line(&header);
        self.indent += 1;
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    /// A Rust `while` in a dialect that has one stays the loop the author wrote; one that does not gets a
    /// counted loop with a constant ceiling and an early `break` on the data-dependent test (GLSL ES 1.00 has
    /// no `while`, and a `for` whose condition is not a constant expression is refused too).
    fn while_statement(&mut self, it: &syn::ExprWhile) -> Result<(), syn::Error> {
        let condition = self.expression(&it.cond)?;
        if S::HAS_WHILE {
            self.line(&format!("while ({condition}) {{"));
            self.indent += 1;
            self.block(&it.body)?;
            self.indent -= 1;
            self.line("}");
            return Ok(());
        }
        let index = self.loops;
        self.loops += 1;
        let counter = format!("_loop{index}");
        let header = S::for_header(&counter, "0", "<", &format!("{}", self.ceiling));
        self.line(&header);
        self.indent += 1;
        self.line(&format!("if (!{condition}) {{ break; }}"));
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    fn expression(&mut self, expression: &syn::Expr) -> Result<String, syn::Error> {
        Ok(match expression {
            syn::Expr::Lit(lit) => S::literal(&lit.lit)?,
            syn::Expr::Path(path) => {
                let Some(ident) = path.path.get_ident() else {
                    return Err(syn::Error::new_spanned(
                        path,
                        format!("{} cannot render a multi-segment path", S::NAME),
                    ));
                };
                let name = ident.to_string();
                // a const generic parameter is its default value in the emitted text
                match self.consts.iter().find(|(parameter, _)| *parameter == name) {
                    Some((_, literal)) => literal.clone(),
                    None => name,
                }
            }
            syn::Expr::Paren(paren) => format!("({})", self.expression(&paren.expr)?),
            syn::Expr::Binary(binary) => {
                let left = self.expression(&binary.left)?;
                let right = self.expression(&binary.right)?;
                format!("({left} {} {right})", S::binop(&binary.op)?)
            }
            syn::Expr::Unary(unary) => {
                let value = self.expression(&unary.expr)?;
                format!("({}{value})", S::unop(&unary.op)?)
            }
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return Err(syn::Error::new_spanned(
                        &call.func,
                        format!("{} can only call a named function", S::NAME),
                    ));
                };
                // a turbofish (`f::<N>(…)`) names the same function: the dialect emits the bare name
                let Some(name) = function.path.segments.last().map(|segment| &segment.ident) else {
                    return Err(syn::Error::new_spanned(
                        function,
                        format!("{} can only call a bare function name", S::NAME),
                    ));
                };
                let mut arguments = Vec::new();
                for argument in &call.args {
                    arguments.push(self.expression(argument)?);
                }
                format!(
                    "{}({})",
                    S::call_name(&name.to_string()),
                    arguments.join(", ")
                )
            }
            // `&x` / `&mut x`: an array argument already decays to a pointer, so the reference is written
            // as its inner expression
            syn::Expr::Reference(reference) => self.expression(&reference.expr)?,
            syn::Expr::Index(index) => {
                let base = self.expression(&index.expr)?;
                let at = self.expression(&index.index)?;
                format!("{base}[{at}]")
            }
            syn::Expr::Field(field) => {
                let base = self.expression(&field.base)?;
                let member = match &field.member {
                    syn::Member::Named(name) => name.to_string(),
                    syn::Member::Unnamed(index) => index.index.to_string(),
                };
                format!("{base}.{member}")
            }
            syn::Expr::Cast(cast) => {
                let value = self.expression(&cast.expr)?;
                format!("{}({value})", S::ty(&cast.ty)?)
            }
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    format!(
                        "{} cannot render this expression; the subset is literals, paths, calls, fields, casts, binary, unary and parentheses",
                        S::NAME
                    ),
                ));
            }
        })
    }
}

/// An array length folded to a decimal literal: a literal, a folded const parameter, and sums and products
/// of those.
fn fold_length(
    length: &syn::Expr,
    values: &[(String, String)],
    dialect: &str,
) -> Result<String, syn::Error> {
    fn number(expr: &syn::Expr, values: &[(String, String)], dialect: &str) -> Option<i128> {
        match expr {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(value),
                ..
            }) => value.base10_parse::<i128>().ok(),
            syn::Expr::Path(path) => {
                let ident = path.path.get_ident()?;
                let wanted = ident.to_string();
                values
                    .iter()
                    .find(|(key, _)| *key == wanted)
                    .and_then(|(_, literal)| literal.parse::<i128>().ok())
            }
            syn::Expr::Binary(binary) => {
                let left = number(&binary.left, values, dialect)?;
                let right = number(&binary.right, values, dialect)?;
                match binary.op {
                    syn::BinOp::Add(_) => Some(left + right),
                    syn::BinOp::Sub(_) => Some(left - right),
                    syn::BinOp::Mul(_) => Some(left * right),
                    syn::BinOp::Div(_) => Some(left / right),
                    _ => None,
                }
            }
            syn::Expr::Paren(paren) => number(&paren.expr, values, dialect),
            _ => None,
        }
    }
    fn symbolic(expr: &syn::Expr, values: &[(String, String)], dialect: &str) -> Option<String> {
        match expr {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(value),
                ..
            }) => Some(value.base10_digits().to_string()),
            syn::Expr::Path(path) => {
                let ident = path.path.get_ident()?;
                let wanted = ident.to_string();
                values
                    .iter()
                    .find(|(key, _)| *key == wanted)
                    .map(|(_, value)| value.clone())
            }
            syn::Expr::Binary(binary) => {
                let left = symbolic(&binary.left, values, dialect)?;
                let right = symbolic(&binary.right, values, dialect)?;
                let op = match binary.op {
                    syn::BinOp::Add(_) => "+",
                    syn::BinOp::Sub(_) => "-",
                    syn::BinOp::Mul(_) => "*",
                    syn::BinOp::Div(_) => "/",
                    _ => return None,
                };
                Some(format!("({left} {op} {right})"))
            }
            syn::Expr::Paren(paren) => symbolic(&paren.expr, values, dialect),
            _ => None,
        }
    }
    if let Some(value) = number(length, values, dialect) {
        return Ok(value.to_string());
    }
    symbolic(length, values, dialect).ok_or_else(|| {
        syn::Error::new_spanned(
            length,
            format!("a {dialect} array length must be a literal or a const parameter with a value"),
        )
    })
}

/// The slice inside `&[T]` or `&mut [T]`.
fn slice_of(ty: &syn::Type) -> Option<&syn::TypeSlice> {
    match ty {
        syn::Type::Reference(reference) => match &*reference.elem {
            syn::Type::Slice(slice) => Some(slice),
            _ => None,
        },
        syn::Type::Paren(paren) => slice_of(&paren.elem),
        _ => None,
    }
}

/// The array type inside `&[T; N]`, `&mut [T; N]` or `[T; N]`.
fn array_of(ty: &syn::Type) -> Option<&syn::TypeArray> {
    match ty {
        syn::Type::Array(array) => Some(array),
        syn::Type::Reference(reference) => match &*reference.elem {
            syn::Type::Array(array) => Some(array),
            _ => None,
        },
        syn::Type::Paren(paren) => array_of(&paren.elem),
        _ => None,
    }
}

/// The compound-assignment operator a `BinOp` is, when it is one.
fn assign_operator(op: &syn::BinOp) -> Option<&'static str> {
    Some(match op {
        syn::BinOp::AddAssign(_) => "+",
        syn::BinOp::SubAssign(_) => "-",
        syn::BinOp::MulAssign(_) => "*",
        syn::BinOp::DivAssign(_) => "/",
        syn::BinOp::RemAssign(_) => "%",
        syn::BinOp::BitXorAssign(_) => "^",
        syn::BinOp::BitAndAssign(_) => "&",
        syn::BinOp::BitOrAssign(_) => "|",
        syn::BinOp::ShlAssign(_) => "<<",
        syn::BinOp::ShrAssign(_) => ">>",
        _ => return None,
    })
}

/// The `Item` type of a type parameter bounded by `Iterator`/`IntoIterator` in the signature
/// (either inline `I: Iterator<Item = T>` or in a `where` predicate).
fn iterator_item(function: &syn::ItemFn, name: &str) -> Option<syn::Type> {
    let scan_bounds =
        |bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, syn::token::Plus>| {
            for bound in bounds {
                if let syn::TypeParamBound::Trait(tb) = bound {
                    if let Some(segment) = tb.path.segments.last() {
                        if segment.ident == "Iterator" || segment.ident == "IntoIterator" {
                            if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                                for arg in &args.args {
                                    if let syn::GenericArgument::AssocType(binding) = arg {
                                        if binding.ident == "Item" {
                                            return Some(binding.ty.clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            None
        };
    for parameter in &function.sig.generics.params {
        if let syn::GenericParam::Type(tp) = parameter {
            if tp.ident == name {
                if let Some(item) = scan_bounds(&tp.bounds) {
                    return Some(item);
                }
            }
        }
    }
    if let Some(where_clause) = &function.sig.generics.where_clause {
        for predicate in &where_clause.predicates {
            if let syn::WherePredicate::Type(pt) = predicate {
                if let syn::Type::Path(path) = &pt.bounded_ty {
                    if path.path.is_ident(name) {
                        if let Some(item) = scan_bounds(&pt.bounds) {
                            return Some(item);
                        }
                    }
                }
            }
        }
    }
    None
}

/// One function, written in the dialect's spelling.
pub(crate) fn definition<S: Spelling>(
    function: &syn::ItemFn,
    ceiling: Option<u32>,
    values: &[(String, String)],
) -> Result<String, syn::Error> {
    // const generics are allowed when the attribute supplies their value: the value is what the body means and
    // the emitted text spells it as a literal. Type and lifetime parameters have no rendering at all.
    let mut folded: Vec<(String, String)> = Vec::new();
    let mut type_items: Vec<(String, String)> = Vec::new();
    for parameter in &function.sig.generics.params {
        match parameter {
            syn::GenericParam::Const(parameter) => {
                let name = parameter.ident.to_string();
                // a value in the attribute is the default spelling; otherwise the emitted text keeps
                // a {{NAME}} placeholder for the CLI (`maph metal --node X --const NAME=...)` to fill.
                match values.iter().find(|(key, _)| *key == name) {
                    Some((_, literal)) => folded.push((name, literal.clone())),
                    None => folded.push((name.clone(), format!("{{{{{name}}}}}"))),
                }
            }
            syn::GenericParam::Type(tp) => {
                let name = tp.ident.to_string();
                match iterator_item(function, &name) {
                    Some(item) => {
                        type_items.push((name, S::ty(&item)?));
                    }
                    None => {
                        return Err(syn::Error::new_spanned(
                            tp,
                            format!(
                                "{} only allows type parameters bounded by `Iterator<Item = T>`; `{name}` has no Item bound",
                                S::NAME
                            ),
                        ));
                    }
                }
            }
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    format!(
                        "{} has no lifetime parameters; write a monomorphic function",
                        S::NAME
                    ),
                ));
            }
        }
    }
    let name = function.sig.ident.to_string();
    let mut parameters: Vec<String> = Vec::new();
    let mut arrays: Vec<(String, String, String)> = Vec::new();
    let mut iterators: Vec<(String, String)> = Vec::new();
    for argument in &function.sig.inputs {
        match argument {
            syn::FnArg::Typed(typed) => {
                let syn::Pat::Ident(pattern) = &*typed.pat else {
                    return Err(syn::Error::new_spanned(
                        typed,
                        format!("a {} parameter must name one variable", S::NAME),
                    ));
                };
                let name = pattern.ident.to_string();
                if let syn::Type::Path(path) = &*typed.ty {
                    if let Some(ident) = path.path.get_ident() {
                        if let Some((_, item)) =
                            type_items.iter().find(|(n, _)| *n == ident.to_string())
                        {
                            iterators.push((name.clone(), item.clone()));
                            parameters.push(S::slice_parameter(&name, item));
                            continue;
                        }
                    }
                }
                let declaration = match array_of(&typed.ty) {
                    Some(array) => {
                        let element = S::ty(&array.elem)?;
                        let length = fold_length(&array.len, &folded, S::NAME)?;
                        arrays.push((name.clone(), element.clone(), length.clone()));
                        S::array_parameter(&name, &element, &length)
                    }
                    None => match slice_of(&typed.ty) {
                        Some(slice) => S::slice_parameter(&name, &S::ty(&slice.elem)?),
                        None => S::parameter(&name, &S::ty(&typed.ty)?),
                    },
                };
                parameters.push(declaration);
            }
            syn::FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    format!("{} functions have no `self`", S::NAME),
                ));
            }
        }
    }
    let returns = match &function.sig.output {
        syn::ReturnType::Default => None,
        syn::ReturnType::Type(_, ty) => Some(S::ty(ty)?),
    };
    let mut body = Body::<S>::new(ceiling);
    body.consts = folded;
    body.arrays = arrays;
    body.iterators = iterators;
    body.block(&function.block)?;
    let signature = S::signature(&name, &parameters, returns.as_deref());
    Ok(format!("{signature}\n{}}}\n", body.out))
}

/// A template spelling: every const generic parameter is left as a `{{NAME}}` placeholder so a
/// host (the CLI, with `--const NAME=...`) can choose the instantiation, and one emitted body
/// serves every dimension. `values` still provides defaults for the dialect's folding of anything
/// that must be numeric at compile time; placeholders are substituted at render time in `gl`.
pub(crate) fn template<S: Spelling>(
    function: &syn::ItemFn,
    ceiling: Option<u32>,
) -> Result<String, syn::Error> {
    let mut with_markers: Vec<(String, String)> = Vec::new();
    for parameter in &function.sig.generics.params {
        if let syn::GenericParam::Const(parameter) = parameter {
            let name = parameter.ident.to_string();
            with_markers.push((name.clone(), format!("{{{{{name}}}}}")));
        }
    }
    definition::<S>(function, ceiling, &with_markers)
}
