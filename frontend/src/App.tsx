import { Editor } from "@monaco-editor/react";
import { useRef, useState } from "react";
import "./App.css";

const url = "http://127.0.0.1:3000/realtime";

function App() {
  const editorRef = useRef(null);
  const [lang, setLang] = useState("javascript");
  const [text, setText] = useState("");
  const eventSourceRef = useRef<EventSource | null>(null);

  const sseHandle = () => {
    if (eventSourceRef.current) return;

    const eventSource = new EventSource(url);

    eventSourceRef.current = eventSource;

    eventSource.onmessage = (event) => {
      setText(event.data);
    };
  };
  sseHandle();

  function handleEditorDidMount(editor: any, monaco: any) {
    editorRef.current = editor;
  }

  function showValue() {
    alert(
      (editorRef.current as unknown as { getValue: () => void }).getValue(),
    );
  }

  return (
    <>
      <div className="flex bg-black w-screen h-screen">
        <div className=" border-blue-900">
          <select
            id="lang"
            value={lang}
            onChange={(e) => setLang(e.target.value)}
            className="text-blue-300 border-blue-900 bg-black py-2 px-4"
          >
            <option value="plaintext">plaintext</option>
            <option value="json">json</option>
            <option value="abap">abap</option>
            <option value="apex">apex</option>
            <option value="azcli">azcli</option>
            <option value="bat">bat</option>
            <option value="bicep">bicep</option>
            <option value="cameligo">cameligo</option>
            <option value="clojure">clojure</option>
            <option value="coffeescript">coffeescript</option>
            <option value="c">c</option>
            <option value="cpp">cpp</option>
            <option value="csharp">csharp</option>
            <option value="csp">csp</option>
            <option value="css">css</option>
            <option value="cypher">cypher</option>
            <option value="dart">dart</option>
            <option value="dockerfile">dockerfile</option>
            <option value="ecl">ecl</option>
            <option value="elixir">elixir</option>
            <option value="flow9">flow9</option>
            <option value="fsharp">fsharp</option>
            <option value="freemarker2">freemarker2</option>
            <option value="freemarker2.tag-angle.interpolation-dollar">
              freemarker2.tag-angle.interpolation-dollar
            </option>
            <option value="freemarker2.tag-bracket.interpolation-dollar">
              freemarker2.tag-bracket.interpolation-dollar
            </option>
            <option value="freemarker2.tag-angle.interpolation-bracket">
              freemarker2.tag-angle.interpolation-bracket
            </option>
            <option value="freemarker2.tag-bracket.interpolation-bracket">
              freemarker2.tag-bracket.interpolation-bracket
            </option>
            <option value="freemarker2.tag-auto.interpolation-dollar">
              freemarker2.tag-auto.interpolation-dollar
            </option>
            <option value="freemarker2.tag-auto.interpolation-bracket">
              freemarker2.tag-auto.interpolation-bracket
            </option>
            <option value="go">go</option>
            <option value="graphql">graphql</option>
            <option value="handlebars">handlebars</option>
            <option value="hcl">hcl</option>
            <option value="html">html</option>
            <option value="ini">ini</option>
            <option value="java">java</option>
            <option value="javascript">javascript</option>
            <option value="julia">julia</option>
            <option value="kotlin">kotlin</option>
            <option value="less">less</option>
            <option value="lexon">lexon</option>
            <option value="lua">lua</option>
            <option value="liquid">liquid</option>
            <option value="m3">m3</option>
            <option value="markdown">markdown</option>
            <option value="mdx">mdx</option>
            <option value="mips">mips</option>
            <option value="msdax">msdax</option>
            <option value="mysql">mysql</option>
            <option value="objective-">objective-c</option>
            <option value="pascal">pascal</option>
            <option value="pascaligo">pascaligo</option>
            <option value="perl">perl</option>
            <option value="pgsql">pgsql</option>
            <option value="php">php</option>
            <option value="pla">pla</option>
            <option value="postiats">postiats</option>
            <option value="powerquery">powerquery</option>
            <option value="powershell">powershell</option>
            <option value="proto">proto</option>
            <option value="pug">pug</option>
            <option value="python">python</option>
            <option value="qsharp">qsharp</option>
            <option value="r">r</option>
            <option value="razor">razor</option>
            <option value="redis">redis</option>
            <option value="redshift">redshift</option>
            <option value="restructuredtext">restructuredtext</option>
            <option value="ruby">ruby</option>
            <option value="rust">rust</option>
            <option value="sb">sb</option>
            <option value="scala">scala</option>
            <option value="scheme">scheme</option>
            <option value="scss">scss</option>
            <option value="shell">shell</option>
            <option value="sol">sol</option>
            <option value="aes">aes</option>
            <option value="sparql">sparql</option>
            <option value="sql">sql</option>
            <option value="st">st</option>
            <option value="swift">swift</option>
            <option value="systemverilog">systemverilog</option>
            <option value="verilog">verilog</option>
            <option value="tcl">tcl</option>
            <option value="twig">twig</option>
            <option value="typescript">typescript</option>
            <option value="typespec">typespec</option>
            <option value="vb">vb</option>
            <option value="wgsl">wgsl</option>
            <option value="xml">xml</option>
            <option value="yaml">yaml</option>
          </select>

          <Editor
            height="90vh"
            width="50vw"
            language={lang}
            defaultValue="// write your super characters here."
            onMount={handleEditorDidMount}
            theme="vs-dark"
          />
        </div>
        <div>
          <button
            onClick={showValue}
            className="bg-transparent text-blue-700 font-semibold hover:text-white py-2 px-4 border border-blue-900 hover:border-blue-500  rounded"
          >
            スパチャを送る
          </button>
          <Editor
            height="90vh"
            width="50vw"
            defaultLanguage="rhai"
            defaultValue={`fn run(a) {
    let b = a + 1;
    print("Hello world! a = " + a);
}
run(10);
`}
            value={text}
            options={{ readOnly: true }}
            theme="vs-dark"
          />
        </div>
      </div>
    </>
  );
}

export default App;
