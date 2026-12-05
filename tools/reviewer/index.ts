/**
 * An agent that audits ProofCarry's claims.
 *
 * The point of the SDK here is not conversation: it is that the crate already knows things an auditor needs, and the
 * SDK lets an agent *ask*. Three tools, each a `carry` verb that reads the link-time registry -- so the agent sees
 * what the compiler registered, not what a grep can find in the source.
 */

import { CopilotClient, approveAll, defineTool, type SessionEvent } from "@github/copilot-sdk";

const REPO = new URL("../../", import.meta.url).pathname;

/** Run a `carry` verb and hand back its output. The binary is the source of truth; this never parses the source. */
async function carry(args: string[]): Promise<string> {
  const { execFile } = await import("node:child_process");
  return await new Promise((resolve, reject) => {
    execFile(
      "cargo",
      ["run", "-q", "--bin", "carry", "--features", "registry", "--", ...args],
      { cwd: REPO, maxBuffer: 8 * 1024 * 1024 },
      (error, stdout, stderr) => {
        if (error) reject(new Error(stderr || error.message));
        else resolve(stdout);
      },
    );
  });
}

const findClaims = defineTool("find_claims", {
  description:
    "List registered claims whose name, module or sentence contains a phrase. The registry is link-time, so this sees every claim the compiler expanded.",
  parameters: {
    type: "object",
    properties: {
      phrase: { type: "string", description: "Text to match, e.g. 'unit', 'root of unity', 'turn'" },
    },
    required: ["phrase"],
  },
  handler: async (args: { phrase: string }) => ({ output: await carry(["claims", args.phrase]) }),
});

const claimGraph = defineTool("claim_graph", {
  description:
    "Show what claims say they rest on, which claims rest on them, and any edge that names nothing.",
  parameters: {
    type: "object",
    properties: {
      name: { type: "string", description: "One claim to inspect; omit for the whole graph" },
    },
  },
  handler: async (args: { name?: string }) => ({
    output: await carry(args.name ? ["deps", args.name] : ["deps"]),
  }),
});

const symbolRules = defineTool("symbol_rules", {
  description:
    "List each symbol's rules and say whether a claim checks the formula or whether it is still prose.",
  parameters: { type: "object", properties: {} },
  handler: async () => ({ output: await carry(["rules"]) }),
});

const unitHoles = defineTool("unit_holes", {
  description:
    "The unit algebra: implemented products, deliberate refusals, and any pair that composes into a named unit but has no impl.",
  parameters: { type: "object", properties: {} },
  handler: async () => ({ output: await carry(["units"]) }),
});

const prompt =
  process.argv.slice(2).join(" ") ||
  "Audit this crate. Use the tools to find claims whose witness cannot fail, rules that are still prose, and dangling dependencies. Report the findings with the claim names you found. Do not modify any files.";

const client = new CopilotClient();
const session = await client.createSession({
  onPermissionRequest: approveAll,
  // no `model`: the SDK uses the environment default, and a hard-coded name is a guess that costs a failed run
  streaming: true,
  tools: [findClaims, claimGraph, symbolRules, unitHoles],
  systemMessage: {
    content:
      "You are an independent auditor for ProofCarry, a Rust crate where a mathematical claim is a type whose const fn witness() panics when the claim is false. You read the registry through tools. You never edit files. You judge whether a check can actually fail, and you say plainly when a claim is decoration. Be terse and specific: claim name first, then the reason.",
  },
});

session.on((event: SessionEvent) => {
  if (event.type === "assistant.message_delta") process.stdout.write(event.data.deltaContent);
  if (event.type === "tool.execution_start") process.stdout.write(`\n[tool: ${event.data.toolName}]\n`);
});

await session.sendAndWait({ prompt }, 300_000);
process.stdout.write("\n");
await client.stop();
process.exit(0);
