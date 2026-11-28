// A seat's tools as Responses function tools (AGT-149): the same definitions the Claude loop serves
// over MCP (`seatTool`), their zod shapes turned into JSON Schema, and a call run through the same
// handler. The model sees bare names (`narrate`), with no MCP prefix.
import { z } from "zod";
import { reply, type CallToolResult, type SeatTool } from "../turn-session.ts";

/** A function tool as the request carries it. */
export interface FunctionTool {
  type: "function";
  name: string;
  description: string;
  parameters: Record<string, unknown>;
  strict: false;
}

export function functionTool(tool: SeatTool): FunctionTool {
  const schema = z.toJSONSchema(z.object(tool.inputSchema)) as Record<string, unknown>;
  delete schema.$schema;
  return { type: "function", name: tool.name, description: tool.description, parameters: schema, strict: false };
}

/**
 * Runs one function call through its seat tool. Arguments that are not JSON or don't fit the tool's
 * shape, an unknown tool, and a handler that throws each come back as a refused call the model reads,
 * as the MCP server answers them in the Claude loop; the turn goes on.
 */
export async function runTool(tools: readonly SeatTool[], name: string, json: string): Promise<{ input: unknown; result: CallToolResult }> {
  const tool = tools.find((t) => t.name === name);
  if (!tool) return { input: json, result: reply(`No tool named ${name}.`, true) };
  let raw: unknown;
  try {
    raw = json.trim() === "" ? {} : JSON.parse(json);
  } catch {
    return { input: json, result: reply(`The arguments for ${name} are not valid JSON.`, true) };
  }
  const parsed = z.object(tool.inputSchema).safeParse(raw);
  if (!parsed.success) return { input: raw, result: reply(`Invalid arguments for ${name}: ${z.prettifyError(parsed.error)}`, true) };
  try {
    return { input: parsed.data, result: (await tool.handler(parsed.data as never, undefined)) as CallToolResult };
  } catch (error) {
    return { input: parsed.data, result: reply(`${name} failed: ${error instanceof Error ? error.message : String(error)}`, true) };
  }
}
