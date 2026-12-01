export type ApiResponse = {
  ok: boolean;
  message: string;
  data?: unknown;
};

export type Status = {
  concepts: number;
  words: number;
  actions: number;
  skills: number;
  episodes: number;
};

const BASE = (import.meta.env.VITE_GENESIS_API as string | undefined) ?? "http://127.0.0.1:8787";

async function post(path: string, body: unknown): Promise<ApiResponse> {
  const res = await fetch(`${BASE}${path}`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  return (await res.json()) as ApiResponse;
}

export async function fetchStatus(): Promise<{ ok: boolean; status?: Status; dir?: string; error?: string }> {
  try {
    const res = await fetch(`${BASE}/api/status`);
    const body = (await res.json()) as ApiResponse;
    const data = body.data as { status?: Status; dir?: string } | undefined;
    return { ok: body.ok, status: data?.status, dir: data?.dir };
  } catch (err) {
    return { ok: false, error: String(err) };
  }
}

export function teachWord(word: string, features: Record<string, string>) {
  return post("/api/teach", { word, features });
}

export function teachAction(phrase: string, tool: string, objectArg = "object") {
  return post("/api/teach_action", { phrase, tool, object_arg: objectArg });
}

export function teachSkill(
  name: string,
  demo: { tool: string; args: Record<string, string> }[],
  params: Record<string, string>,
  postcondition: Record<string, string>,
) {
  return post("/api/teach_skill", { name, demo, params, postcondition });
}

export function teachSkillDemos(
  name: string,
  demos: { tool: string; args: Record<string, string> }[][],
  postcondition: Record<string, string>,
) {
  return post("/api/teach_skill_demos", { name, demos, postcondition });
}

export function instantiateSkill(name: string, bindings: Record<string, string>) {
  return post("/api/instantiate_skill", { name, bindings });
}

export function correctWord(word: string, features: Record<string, string>) {
  return post("/api/correct", { word, features });
}

export function askWord(word: string) {
  return post("/api/ask", { word, features: {} });
}

export function sendCommand(text: string) {
  return post("/api/command", { text });
}
