import Lean
open Lean

/-- Read a universe level from the JSON. -/
def levelOf (json : Json) : Except String Level := do
  let value ← json.getNat?
  pure (Level.ofNat value)

/-- Read the levels array. -/
def levelsOf (json : Json) : Except String (List Level) := do
  let values ← json.getArr?
  values.toList.mapM levelOf

/-- Build a Lean `Expr` from the serialized graph. -/
partial def build (nodes : Array Json) (index : Nat) : Except String Expr := do
  let some node := nodes[index]? | throw s!"node {index} is out of range"
  let tagJson ← node.getObjVal? "tag"
  let tag ← tagJson.getStr?
  match tag with
  | "const" =>
      let nameJson ← node.getObjVal? "name"
      let name ← nameJson.getStr?
      let levelsJson ← node.getObjVal? "levels"
      let levels ← levelsOf levelsJson
      pure (.const (Name.mkSimple name) levels)
  | "app" =>
      let functionJson ← node.getObjVal? "function"
      let functionIndex ← functionJson.getNat?
      let argumentJson ← node.getObjVal? "argument"
      let argumentIndex ← argumentJson.getNat?
      let function ← build nodes functionIndex
      let argument ← build nodes argumentIndex
      pure (.app function argument)
  | "bvar" =>
      let indexJson ← node.getObjVal? "index"
      let index ← indexJson.getNat?
      pure (.bvar index)
  | "sort" =>
      let levelJson ← node.getObjVal? "level"
      let level ← levelOf levelJson
      pure (.sort level)
  | "lit" =>
      let valueJson ← node.getObjVal? "value"
      let value ← valueJson.getNat?
      pure (.lit (.natVal value))
  | "forall_e" =>
      let nameJson ← node.getObjVal? "name"
      let name ← nameJson.getStr?
      let tyJson ← node.getObjVal? "ty"
      let tyIndex ← tyJson.getNat?
      let bodyJson ← node.getObjVal? "body"
      let bodyIndex ← bodyJson.getNat?
      let ty ← build nodes tyIndex
      let body ← build nodes bodyIndex
      pure (.forallE (Name.mkSimple name) ty body .default)
  | other => throw s!"unknown expression tag `{other}`"

/-- Read the graph, build the expression, and add it as an axiom.
The kernel's `addDeclCore` is the check: a malformed type is refused. -/
def main (args : List String) : IO UInt32 := do
  let some path := args.head?
    | IO.eprintln "usage: lean --run ExprShim.lean <graph.json>"
      return 1
  let text ← IO.FS.readFile path
  let json ←
    match Json.parse text with
    | .ok json => pure json
    | .error error =>
        IO.eprintln s!"json: {error}"
        return 1
  let nodesJson ←
    match json.getObjVal? "nodes" with
    | .ok value => pure value
    | .error error =>
        IO.eprintln s!"nodes: {error}"
        return 1
  let nodes ←
    match nodesJson.getArr? with
    | .ok value => pure value
    | .error error =>
        IO.eprintln s!"nodes: {error}"
        return 1
  let rootJson ←
    match json.getObjVal? "root" with
    | .ok value => pure value
    | .error error =>
        IO.eprintln s!"root: {error}"
        return 1
  let root ←
    match rootJson.getNat? with
    | .ok value => pure value
    | .error error =>
        IO.eprintln s!"root: {error}"
        return 1
  let expression ←
    match build nodes root with
    | .ok expression => pure expression
    | .error error =>
        IO.eprintln s!"expr: {error}"
        return 1
  let env ← importModules
    #[{ module := `Lean, importAll := false, isExported := false, isMeta := false }]
    {}
  let declaration := Declaration.axiomDecl
    (AxiomVal.mk (ConstantVal.mk `Statement [] expression) false)
  let env ←
    match env.addDeclCore 400000 1000 declaration none with
    | .ok env => pure env
    | .error error =>
        let message ← (error.toMessageData {}).toString
        IO.eprintln s!"kernel refused: {message}"
        return 1
  if env.contains `Statement then
    IO.println "checked: Statement"
    return 0
  else
    IO.eprintln "the declaration did not land"
    return 1
