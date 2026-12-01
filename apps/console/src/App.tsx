import { useEffect, useState } from "react";
import {
  askWord,
  correctWord,
  fetchStatus,
  instantiateSkill,
  sendCommand,
  teachAction,
  teachSkill,
  teachSkillDemos,
  teachWord,
  type ApiResponse,
  type Status,
} from "./api";

function parseJson<T>(raw: string): T {
  return JSON.parse(raw) as T;
}

function parseFeatures(raw: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of raw.split(/\r?\n/)) {
    const text = line.trim();
    if (!text) continue;
    const idx = Math.max(text.indexOf("="), text.indexOf("："), text.indexOf(":"));
    if (idx <= 0) continue;
    const key = text.slice(0, idx).trim();
    const value = text.slice(idx + 1).trim();
    if (key && value) out[key] = value;
  }
  return out;
}

export default function App() {
  const [status, setStatus] = useState<Status | null>(null);
  const [dir, setDir] = useState<string>("");
  const [word, setWord] = useState("杯子");
  const [features, setFeatures] = useState("形状=圆柱\n颜色=红\n用途=喝水");
  const [phrase, setPhrase] = useState("拿");
  const [tool, setTool] = useState("grasp");
  const [skillName, setSkillName] = useState("place_object");
  const [demoText, setDemoText] = useState(
    JSON.stringify(
      [
        { tool: "grasp", args: { object: "cup" } },
        { tool: "place", args: { object: "cup", target: "table" } },
      ],
      null,
      2,
    ),
  );
  const [paramsText, setParamsText] = useState('{"object":"object","target":"target"}');
  const [postText, setPostText] = useState('{"placed":"$object","at":"$target"}');
  const [demosText, setDemosText] = useState(
    JSON.stringify(
      [
        [
          { tool: "grasp", args: { object: "cup" } },
          { tool: "place", args: { object: "cup", target: "table" } },
        ],
        [
          { tool: "grasp", args: { object: "apple" } },
          { tool: "place", args: { object: "apple", target: "desk" } },
        ],
      ],
      null,
      2,
    ),
  );
  const [bindingsText, setBindingsText] = useState('{"object":"apple","target":"desk"}');
  const [command, setCommand] = useState("拿杯子");
  const [response, setResponse] = useState<ApiResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>("");

  async function refresh() {
    const res = await fetchStatus();
    if (res.ok && res.status) {
      setStatus(res.status);
      setDir(res.dir ?? "");
      setError("");
    } else {
      setError(res.error ?? "核心未启动：cargo run -p zera-daemon -- data");
    }
  }

  useEffect(() => {
    void refresh();
    const timer = setInterval(() => void refresh(), 5000);
    return () => clearInterval(timer);
  }, []);

  async function run(action: () => Promise<ApiResponse>) {
    setBusy(true);
    try {
      const res = await action();
      setResponse(res);
      await refresh();
    } catch (err) {
      setResponse({ ok: false, message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <img className="brand-icon" src="/zera-icon.png" alt="Zera" />
          <div>
            <h1>Zera</h1>
            <p>一个从零被教的数字婴儿</p>
          </div>
        </div>

        <section className="card">
          <h2>状态</h2>
          {error ? (
            <p className="error">{error}</p>
          ) : (
            <dl>
              <div><dt>概念</dt><dd>{status?.concepts ?? "—"}</dd></div>
              <div><dt>词</dt><dd>{status?.words ?? "—"}</dd></div>
              <div><dt>动作</dt><dd>{status?.actions ?? "—"}</dd></div>
              <div><dt>技能</dt><dd>{status?.skills ?? "—"}</dd></div>
              <div><dt>经历</dt><dd>{status?.episodes ?? "—"}</dd></div>
            </dl>
          )}
          <p className="path">{dir}</p>
        </section>

        <section className="card hint">
          <h2>怎么教</h2>
          <ol>
            <li>给它一个词，并用“特征=值”描述你指的东西。</li>
            <li>问它这个词，检查它是否真的记住了。</li>
            <li>说错了就用“纠正”覆盖特征。</li>
            <li>先教它一个动作短语，再用“短语 + 词”检查指令。</li>
          </ol>
        </section>
      </aside>

      <main className="main">
        <header className="top">
          <div>
            <h2>教学控制台</h2>
            <p>没有 LLM。词义由你提供，记忆在 Rust 核心里。</p>
          </div>
          <button className="ghost" onClick={() => void refresh()} disabled={busy}>
            刷新
          </button>
        </header>

        <section className="panel">
          <h3>教一个词</h3>
          <label>
            词
            <input value={word} onChange={(e) => setWord(e.target.value)} placeholder="杯子" />
          </label>
          <label>
            特征（每行 key=value）
            <textarea rows={5} value={features} onChange={(e) => setFeatures(e.target.value)} />
          </label>
          <div className="row">
            <button disabled={busy} onClick={() => void run(() => teachWord(word, parseFeatures(features)))}>
              教这个词
            </button>
            <button className="secondary" disabled={busy} onClick={() => void run(() => correctWord(word, parseFeatures(features)))}>
              纠正
            </button>
            <button className="secondary" disabled={busy} onClick={() => void run(() => askWord(word))}>
              问它
            </button>
          </div>
        </section>

        <section className="panel">
          <h3>教一个动作</h3>
          <p className="muted">不是写死动词表：你告诉它“这个说法 → 这个工具”。</p>
          <div className="row">
            <input value={phrase} onChange={(e) => setPhrase(e.target.value)} placeholder="拿 / 抓 / 打开" />
            <input value={tool} onChange={(e) => setTool(e.target.value)} placeholder="grasp" />
            <button disabled={busy} onClick={() => void run(() => teachAction(phrase, tool))}>
              教动作
            </button>
          </div>
        </section>

        <section className="panel">
          <h3>教一个技能（一次示范）</h3>
          <p className="muted">演示一次，把对象/目标变成参数；换对象时应能复用。</p>
          <label>
            技能名
            <input value={skillName} onChange={(e) => setSkillName(e.target.value)} />
          </label>
          <label>
            示范动作 JSON
            <textarea rows={6} value={demoText} onChange={(e) => setDemoText(e.target.value)} />
          </label>
          <label>
            参数映射（工具参数 → 参数名）
            <textarea rows={2} value={paramsText} onChange={(e) => setParamsText(e.target.value)} />
          </label>
          <label>
            后置条件（$参数 可替换）
            <textarea rows={2} value={postText} onChange={(e) => setPostText(e.target.value)} />
          </label>
          <div className="row">
            <button
              disabled={busy}
              onClick={() =>
                void run(() =>
                  teachSkill(
                    skillName,
                    parseJson(demoText),
                    parseJson(paramsText),
                    parseJson(postText),
                  ),
                )
              }
            >
              教技能（显式参数）
            </button>
          </div>
          <label>
            两次示范 JSON（自动发现参数）
            <textarea rows={8} value={demosText} onChange={(e) => setDemosText(e.target.value)} />
          </label>
          <div className="row">
            <button
              className="secondary"
              disabled={busy}
              onClick={() =>
                void run(() =>
                  teachSkillDemos(skillName, parseJson(demosText), parseJson(postText)),
                )
              }
            >
              从示范归纳
            </button>
          </div>
          <label>
            换对象执行（绑定参数）
            <textarea rows={2} value={bindingsText} onChange={(e) => setBindingsText(e.target.value)} />
          </label>
          <div className="row">
            <button
              className="secondary"
              disabled={busy}
              onClick={() =>
                void run(() => instantiateSkill(skillName, parseJson(bindingsText)))
              }
            >
              实例化
            </button>
          </div>
        </section>

        <section className="panel">
          <h3>给它一个指令</h3>
          <div className="row">
            <input
              value={command}
              onChange={(e) => setCommand(e.target.value)}
              placeholder="拿杯子 / 找苹果 / 看红灯"
            />
            <button disabled={busy} onClick={() => void run(() => sendCommand(command))}>
              执行
            </button>
          </div>
        </section>

        <section className="panel response">
          <h3>它的反应</h3>
          {response ? (
            <>
              <p className={response.ok ? "ok" : "error"}>{response.message}</p>
              <pre>{JSON.stringify(response.data ?? response, null, 2)}</pre>
            </>
          ) : (
            <p className="muted">还没有互动。</p>
          )}
        </section>
      </main>
    </div>
  );
}
