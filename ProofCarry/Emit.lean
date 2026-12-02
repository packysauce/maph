import Lean
import Starter

/-!
Reading Lean's proofs into the written form.

This is the proposer. It never decides whether a claim is true; it only writes
down what Lean already holds, in a shape small enough that the Rust side can be
read in one sitting.
-/

open Lean Lean.Elab Lean.Elab.Command Lean.Meta

namespace ProofCarry

/-! ## The written form -/

inductive NatExpr where
  | lit (n : Nat)
  | var (s : String)
  | succ (e : NatExpr)
  | add (a b : NatExpr)
deriving Inhabited, Repr

inductive Shape where
  | var (s : String)
  | nat (n : NatExpr)
  | and (a b : Shape)
  | or (a b : Shape)
  | refutes (a : Shape)
  | same (l r : NatExpr)
deriving Inhabited, Repr

inductive Proof where
  | refl
  | hole
  | lemma (name : String)
  | var (s : String)
  | maker (name : String) (parts : List Proof)
  | take (part : String) (of : Proof)
deriving Inhabited, Repr

structure Param where
  name : String
  ty : Shape
deriving Inhabited, Repr

structure Claim where
  name : String
  statement : String := ""
  typeParams : List String := []
  params : List Param := []
  goal : Shape := .var "?"
  proof : Proof := .hole
  assumptions : List String := []
deriving Inhabited, Repr

/-! ## Writing the form out -/

partial def NatExpr.toJson : NatExpr → Json
  | .lit n => Json.mkObj [("lit", Json.num (JsonNumber.fromNat n))]
  | .var s => Json.mkObj [("var", Json.str s)]
  | .succ e => Json.mkObj [("succ", e.toJson)]
  | .add a b => Json.mkObj [("add", Json.arr #[a.toJson, b.toJson])]

partial def Shape.toJson : Shape → Json
  | .var s => Json.mkObj [("var", Json.str s)]
  | .nat n => Json.mkObj [("nat", n.toJson)]
  | .and a b => Json.mkObj [("and", Json.arr #[a.toJson, b.toJson])]
  | .or a b => Json.mkObj [("or", Json.arr #[a.toJson, b.toJson])]
  | .refutes a => Json.mkObj [("refutes", a.toJson)]
  | .same l r => Json.mkObj [("same", Json.arr #[l.toJson, r.toJson])]

partial def Proof.toJson : Proof → Json
  | .refl => Json.str "refl"
  | .hole => Json.str "hole"
  | .lemma n => Json.mkObj [("lemma", Json.str n)]
  | .var s => Json.mkObj [("var", Json.str s)]
  | .maker n parts =>
    Json.mkObj [("maker", Json.mkObj [
      ("name", Json.str n),
      ("parts", Json.arr (parts.toArray.map Proof.toJson))])]
  | .take p of =>
    Json.mkObj [("take", Json.mkObj [("part", Json.str p), ("of", of.toJson)])]

def Param.toJson (p : Param) : Json :=
  Json.mkObj [("name", Json.str p.name), ("ty", p.ty.toJson)]

def Claim.toJson (c : Claim) : Json :=
  Json.mkObj [
    ("name", Json.str c.name),
    ("statement", Json.str c.statement),
    ("type_params", Json.arr (c.typeParams.toArray.map Json.str)),
    ("params", Json.arr (c.params.toArray.map Param.toJson)),
    ("goal", c.goal.toJson),
    ("proof", c.proof.toJson),
    ("assumptions", Json.arr (c.assumptions.toArray.map Json.str)),
  ]

/-! ## Reading expressions -/

/-- The names Lean actually gave its binders, keyed by the variable inside. -/
abbrev Locals := List (FVarId × String)

private def nameOf (locals : Locals) (id : FVarId) : String :=
  match locals.find? (fun (k, _) => k == id) with
  | some (_, n) => n
  | none => id.name.toString

private def lastTwo (e : Expr) : Option (Expr × Expr) :=
  match e.getAppArgs.toList.reverse with
  | b :: a :: _ => some (a, b)
  | _ => none

private def lastOne (e : Expr) : Option Expr :=
  match e.getAppArgs.toList.reverse with
  | a :: _ => some a
  | _ => none

/-- A number, as far as we can tell. -/
partial def readNat (locals : Locals) (e : Expr) : Option NatExpr :=
  let e := e.consumeMData
  match e with
  | .fvar id => some (.var (nameOf locals id))
  | _ =>
    match e.nat? with
    | some n => some (.lit n)
    | none =>
      let fn := e.getAppFn
      if fn.isConstOf ``HAdd.hAdd || fn.isConstOf ``Nat.add then
        match lastTwo e with
        | some (a, b) => do
          return .add (← readNat locals a) (← readNat locals b)
        | none => none
      else if fn.isConstOf ``Nat.succ then
        match lastOne e with
        | some a => do
          return .succ (← readNat locals a)
        | none => none
      else
        none

/-- The shape of a claim, if we have a shape for it. -/
partial def readShape (locals : Locals) (e : Expr) : Option Shape :=
  let e := e.consumeMData
  match e with
  | .fvar id => some (.var (nameOf locals id))
  | _ =>
    match readNat locals e with
    | some n => some (.nat n)
    | none =>
      let fn := e.getAppFn
      if fn.isConstOf ``Eq then
        match lastTwo e with
        | some (l, r) => do
          return .same (← readNat locals l) (← readNat locals r)
        | none => none
      else if fn.isConstOf ``And then
        match lastTwo e with
        | some (a, b) => do
          return .and (← readShape locals a) (← readShape locals b)
        | none => none
      else if fn.isConstOf ``Or then
        match lastTwo e with
        | some (a, b) => do
          return .or (← readShape locals a) (← readShape locals b)
        | none => none
      else if fn.isConstOf ``Not then
        match lastOne e with
        | some a => do
          return .refutes (← readShape locals a)
        | none => none
      else
        none

/-- The proof, as far as we have rules for. -/
partial def readProof (locals : Locals) (e : Expr) : Option Proof :=
  let e := e.consumeMData
  match e with
  | .fvar id => some (.var (nameOf locals id))
  | _ =>
    let fn := e.getAppFn
    if fn.isConstOf ``Eq.refl || fn.isConstOf ``rfl then
      some .refl
    else if fn.isConstOf ``And.intro then
      match lastTwo e with
      | some (a, b) => do
        return .maker "And.intro" [← readProof locals a, ← readProof locals b]
      | none => none
    else if fn.isConstOf ``And.left then
      match lastOne e with
      | some a => do
        return .take "left" (← readProof locals a)
      | none => none
    else if fn.isConstOf ``And.right then
      match lastOne e with
      | some a => do
        return .take "right" (← readProof locals a)
      | none => none
    else if fn.isConstOf ``Or.inl then
      match lastOne e with
      | some a => do
        return .maker "Or.inl" [← readProof locals a]
      | none => none
    else if fn.isConstOf ``Or.inr then
      match lastOne e with
      | some a => do
        return .maker "Or.inr" [← readProof locals a]
      | none => none
    else
      none

/-! ## Reading a claim -/

private def shortName (n : Name) : String :=
  match n with
  | .str _ s => s
  | other => other.toString

private def readClaim (env : Environment) (name : Name) : CommandElabM Claim := do
  let some ci := env.find? name
    | throwError "carry: no declaration named {name}"
  let value ← match ci with
    | .thmInfo v => pure v.value
    | .defnInfo v => pure v.value
    | _ => throwError "carry: {name} is not a theorem or a definition"

  let statement ← liftTermElabM do
    let f ← ppExpr ci.type
    return f.pretty

  -- Split the statement into what is taken as given and what is claimed.
  let (locals, binders, goalExpr) ← liftTermElabM do
    forallTelescopeReducing ci.type fun xs body => do
      let mut names : Locals := []
      let mut out : Array (String × Expr) := #[]
      for x in xs do
        let d ← getFVarLocalDecl x
        names := names.concat (d.fvarId, d.userName.toString)
        out := out.push (d.userName.toString, d.type)
      return (names, out, body)

  let some goal := readShape locals goalExpr
    | throwError "carry: no shape for the goal of {name}\nthe claim was not carried"

  let mut typeParams : List String := []
  let mut params : List Param := []
  for (n, ty) in binders do
    if ty.isSort then
      typeParams := typeParams.concat n
    else if ty.isConstOf ``Nat then
      params := params.concat ⟨n, .nat (.var n)⟩
    else
      let some shape := readShape locals ty
        | throwError "carry: no shape for parameter `{n}` of {name}\nthe claim was not carried"
      params := params.concat ⟨n, shape⟩

  -- What it stands on, and whether it is finished.
  let axioms ← collectAxioms name
  let assumptions := axioms.toList.map (fun n => n.toString) |>.mergeSort (· < ·)
  let unfinished := axioms.contains ``sorryAx

  let proof ←
    if unfinished then
      pure .hole
    else
      let (plocals, inner) ← liftTermElabM do
        lambdaTelescope value fun xs body => do
          let mut names : Locals := []
          for x in xs do
            let d ← getFVarLocalDecl x
            names := names.concat (d.fvarId, d.userName.toString)
          return (names, body)
      match readProof plocals inner with
      | some p => pure p
      | none =>
        -- Not a failure: the proof leans on a lemma we do not take apart. Say so,
        -- and let the Rust side decide whether it needed the proof at all.
        let head := inner.consumeMData.getAppFn
        let called := (head.constName?.map (fun n => n.toString)).getD "?"
        pure (.lemma called)

  return {
    name := shortName name
    statement := statement
    typeParams := typeParams
    params := params
    goal := goal
    proof := proof
    assumptions := assumptions
  }

/-! ## The command -/

private def isSpace (c : Char) : Bool :=
  c == ' ' || c == '\t' || c == '\r' || c == '\n'

private def trimStr (s : String) : String :=
  String.ofList ((s.toList.dropWhile isSpace).reverse.dropWhile isSpace).reverse

private def readClaimNames : CommandElabM (List String) := do
  let text ← liftIO (IO.FS.readFile "sources/claims.txt")
  let mut out : List String := []
  for line in text.splitOn "\n" do
    let line := trimStr ((line.splitOn "#").headD "")
    if line.isEmpty then continue
    let name := trimStr ((line.splitOn ":").headD "")
    if !name.isEmpty then
      out := out.concat name
  return out

private def resolve (env : Environment) (short : String) : CommandElabM Name := do
  let name := short.toName
  if (env.find? name).isSome then return name
  let qualified := `Claim ++ name
  if (env.find? qualified).isSome then return qualified
  throwError "carry: cannot find a declaration named `{short}` (tried `{name}`, `{qualified}`)"

syntax (name := emitSheet) "#emit_sheet" : command

@[command_elab emitSheet]
def emitSheetImpl : CommandElab := fun _ => do
  let env ← getEnv
  let names ← readClaimNames
  let mut claims : Array Claim := #[]
  for short in names do
    let name ← resolve env short
    claims := claims.push (← readClaim env name)

  let sheet : Json := Json.mkObj [
    ("format", Json.num (JsonNumber.fromNat 1)),
    ("source", Json.str "sources/Starter.lean"),
    ("claims", Json.arr (claims.map Claim.toJson)),
  ]
  liftIO (IO.FS.writeFile "proofsheet.json" (sheet.pretty ++ "\n"))
  logInfo m!"carry: wrote proofsheet.json with {claims.size} claim(s)"

end ProofCarry
