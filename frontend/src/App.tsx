import { Editor } from "@monaco-editor/react";
import axios from "axios";
import { useEffect, useMemo, useRef, useState } from "react";
import "./App.css";

const BASE = "http://localhost:3000";

type FileChange = { path: string | string[]; content: string };
type FileMap = Record<string, string>;
type TreeNode = { name: string; path: string; children?: TreeNode[] };

const toPath = (path: string | string[]) =>
  (Array.isArray(path) ? path.join("/") : String(path))
    .replace(/\\/g, "/")
    .replace(/^(\.?\/)+/, "");

const join = (a: string, b: string) => (a && b ? `${a}/${b}` : a || b);

const WRAPPERS = new Set([
  "File",
  "Dir",
  "file",
  "dir",
  "files",
  "dirs",
  "children",
  "entries",
  "items",
  "contents",
  "content",
  "root",
]);

function collectFiles(node: any, prefix = "", out: FileMap = {}): FileMap {
  if (Array.isArray(node)) {
    node.forEach((child) => collectFiles(child, prefix, out));
    return out;
  }
  if (!node || typeof node !== "object") return out;

  let here = prefix;
  if (node.path != null) {
    const p = toPath(node.path);
    here = prefix && p.startsWith(`${prefix}/`) ? p : join(prefix, p);
  } else if (typeof node.name === "string") {
    here = join(prefix, node.name);
  }

  if (typeof node.content === "string") {
    out[here] = node.content;
    return out;
  }
  for (const [key, value] of Object.entries(node)) {
    if (key === "path") continue;
    collectFiles(value, WRAPPERS.has(key) ? here : join(here, key), out);
  }
  return out;
}

function buildTree(paths: string[]): TreeNode[] {
  const root: TreeNode = { name: "", path: "", children: [] };
  for (const path of paths) {
    const parts = path.split("/");
    let current = root;
    parts.forEach((name, i) => {
      const isFile = i === parts.length - 1;
      let next = current.children!.find(
        (n) => n.name === name && !n.children === isFile,
      );
      if (!next) {
        next = {
          name,
          path: parts.slice(0, i + 1).join("/"),
          children: isFile ? undefined : [],
        };
        current.children!.push(next);
      }
      current = next;
    });
  }
  const sort = (nodes: TreeNode[]) => {
    nodes.sort(
      (a, b) =>
        Number(!a.children) - Number(!b.children) ||
        a.name.localeCompare(b.name),
    );
    nodes.forEach((n) => n.children && sort(n.children));
  };
  sort(root.children!);
  return root.children!;
}

function Tree({
  nodes,
  selected,
  onSelect,
  depth = 0,
}: {
  nodes: TreeNode[];
  selected: string | null;
  onSelect: (path: string) => void;
  depth?: number;
}) {
  const indent = { paddingLeft: depth * 12 + 8 };
  return (
    <>
      {nodes.map((node) =>
        node.children ? (
          <details key={`d:${node.path}`} open>
            <summary
              style={indent}
              className="cursor-pointer truncate py-0.5 hover:bg-gray-800"
            >
              {node.name}
            </summary>
            <Tree
              nodes={node.children}
              selected={selected}
              onSelect={onSelect}
              depth={depth + 1}
            />
          </details>
        ) : (
          <button
            key={`f:${node.path}`}
            onClick={() => onSelect(node.path)}
            style={indent}
            title={node.path}
            className={`block w-full truncate py-0.5 text-left ${
              node.path === selected
                ? "bg-blue-900 text-white"
                : "hover:bg-gray-800"
            }`}
          >
            {node.name}
          </button>
        ),
      )}
    </>
  );
}

const LANGUAGES = [
  "plaintext",
  "mugi",
  "json",
  "abap",
  "apex",
  "azcli",
  "bat",
  "bicep",
  "cameligo",
  "clojure",
  "coffeescript",
  "c",
  "cpp",
  "csharp",
  "csp",
  "css",
  "cypher",
  "dart",
  "dockerfile",
  "ecl",
  "elixir",
  "flow9",
  "fsharp",
  "freemarker2",
  "freemarker2.tag-angle.interpolation-dollar",
  "freemarker2.tag-bracket.interpolation-dollar",
  "freemarker2.tag-angle.interpolation-bracket",
  "freemarker2.tag-bracket.interpolation-bracket",
  "freemarker2.tag-auto.interpolation-dollar",
  "freemarker2.tag-auto.interpolation-bracket",
  "go",
  "graphql",
  "handlebars",
  "hcl",
  "html",
  "ini",
  "java",
  "javascript",
  "julia",
  "kotlin",
  "less",
  "lexon",
  "lua",
  "liquid",
  "m3",
  "markdown",
  "mdx",
  "mips",
  "msdax",
  "mysql",
  "objective-c",
  "pascal",
  "pascaligo",
  "perl",
  "pgsql",
  "php",
  "pla",
  "postiats",
  "powerquery",
  "powershell",
  "proto",
  "pug",
  "python",
  "qsharp",
  "r",
  "razor",
  "redis",
  "redshift",
  "restructuredtext",
  "ruby",
  "rust",
  "sb",
  "scala",
  "scheme",
  "scss",
  "shell",
  "sol",
  "aes",
  "sparql",
  "sql",
  "st",
  "swift",
  "systemverilog",
  "verilog",
  "tcl",
  "twig",
  "typescript",
  "typespec",
  "vb",
  "wgsl",
  "xml",
  "yaml",
];

function App() {
  const code = new URLSearchParams(window.location.search).get("code");

  const editorRef = useRef<{
    getValue: () => string;
    setValue: (v: string) => void;
  } | null>(null);
  const [lang, setLang] = useState("javascript");
  const [dir, setDir] = useState<any>(null);
  const [changes, setChanges] = useState<FileMap>({});
  const [selected, setSelected] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [codeToGo, setCodeToGo] = useState("");
  const [sending, setSending] = useState(false);

  useEffect(() => {
    if (!code) return;
    let alive = true;

    const fetchDir = async () => {
      setChanges({});
      try {
        const res = await fetch(`${BASE}/${code}/viewer/dir`);
        if (!res.ok) throw new Error(`error${res.status}`);
        const data = await res.json();
        if (!alive) return;
        setDir(data);
        setError(null);
      } catch (e) {
        if (alive) setError(String(e));
      }
    };

    const es = new EventSource(`${BASE}/${code}/viewer/realtime`);
    es.onopen = fetchDir;
    es.onerror = () => setError("接続できませんでした");
    es.addEventListener("resync", fetchDir);
    es.addEventListener("change", (e) => {
      const change: FileChange = JSON.parse(e.data);
      const path = toPath(change.path);
      setChanges((prev) => ({ ...prev, [path]: change.content }));
      setSelected((prev) => prev ?? path);
    });

    return () => {
      alive = false;
      es.close();
    };
  }, [code]);

  const files = useMemo(
    () => ({ ...collectFiles(dir), ...changes }),
    [dir, changes],
  );
  const tree = useMemo(() => buildTree(Object.keys(files)), [files]);

  // function showValue() {
  //   alert(editorRef.current?.getValue());
  // }

  async function post(path: string) {
    const body = { lang, code: editorRef.current?.getValue() ?? "" };
    setSending(true);
    try {
      return await axios.post(`${BASE}/${code}/viewer/${path}`, body);
    } catch (e) {
      const reason = axios.isAxiosError(e) ? e.response?.data || e.message : e;
      alert(`失敗しました: ${reason}`);
    } finally {
      setSending(false);
    }
  }

  async function sendSuperCharacters() {
    if (await post("super-characters")) alert("送信しました");
  }

  async function sendNotMugiCode() {
    const res = await post("translate");
    if (!res) return;
    editorRef.current?.setValue(res.data.code);
    setLang("mugi");
  }

  if (!code) {
    return (
      <div className="bg-red-800 w-screen h-screen">
        <h1 className="text-9xl text-center align-middle font-bold text-orange-400 ">
          ?code=xxxxxx
        </h1>
        <h2 className="text-7xl text-center align-middle font-bold text-orange-400 ">
          ↓↓配信コード↓↓
        </h2>
        <input
          type="text"
          onChange={(e) => setCodeToGo(e.target.value)}
          id="uow"
          name="uow"
          required
          minLength={100}
          maxLength={100}
          size={10}
          className="text-center w-screen text-9xl bg-white"
        />
        <br />
        <button
          onClick={() => {
            window.location.assign(`/?code=${codeToGo}`);
          }}
          className="text-center w-screen text-7xl bg-black text-yellow-300 hover:bg-gray-400"
        >
          Go!
        </button>
      </div>
    );
  }

  return (
    <div className="fixed inset-0 flex bg-black text-left text-sm text-gray-300">
      <aside className="w-60 shrink-0 overflow-auto border-r border-blue-900">
        <div className="px-2 py-2 font-semibold ">エクスプローラー</div>
        {error && <p className="px-2 py-1 text-red-400">{error}</p>}
        <Tree nodes={tree} selected={selected} onSelect={setSelected} />
        {dir && tree.length === 0 && (
          <div className="px-2">
            <p className="text-red-400">ファイルを読み取れませんでした</p>
            <pre className="whitespace-pre-wrap break-all text-xs">
              {JSON.stringify(dir, null, 2).slice(0, 2000)}
            </pre>
          </div>
        )}
      </aside>

      <main className="flex min-w-0 flex-1 flex-col border-r border-blue-900">
        <div className="flex h-10 shrink-0 items-center truncate px-4 text-gray-300">
          {selected ?? "ファイルを選択してください"}
        </div>
        <div className="min-h-0 flex-1">
          {selected && (
            <Editor
              path={selected}
              value={files[selected] ?? ""}
              options={{ readOnly: true, automaticLayout: true }}
              theme="vs-dark"
            />
          )}
        </div>
      </main>

      <section className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-10 shrink-0 items-center justify-between px-2">
          <select
            id="lang"
            value={lang}
            onChange={(e) => setLang(e.target.value)}
            className="min-w-0 border-blue-900 bg-black px-2 py-1 text-gray-300"
          >
            {LANGUAGES.map((l) => (
              <option key={l} value={l}>
                {l}
              </option>
            ))}
          </select>
        </div>
        <div className="min-h-0 flex-1">
          <Editor
            language={lang}
            defaultValue="// write your super characters here."
            onMount={(editor) => {
              editorRef.current = editor;
            }}
            options={{ automaticLayout: true }}
            theme="vs-dark"
            // className={lang == "mugi" ? "hidden" : ""}
          />
        </div>
        <button
          disabled={sending}
          onClick={() => {
            if (lang == "mugi") sendSuperCharacters();
            else sendNotMugiCode();
          }}
          className="shrink-0 rounded border border-red-900 bg-red-800 px-4 py-1 font-semibold  hover:bg-red-400"
        >
          {sending
            ? "処理中…"
            : lang == "mugi"
              ? "コードを送信する"
              : "コードをトランスパイルする"}
        </button>
      </section>
    </div>
  );
}

export default App;
