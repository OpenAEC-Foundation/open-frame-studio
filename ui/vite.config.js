import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { readFileSync } from "node:fs";

const ocr={
 "worker.min.js":"tesseract.js/dist/worker.min.js",
 "tesseract-core-lstm.wasm.js":"tesseract.js-core/tesseract-core-lstm.wasm.js",
 "nld.traineddata.gz":"@tesseract.js-data/nld/4.0.0_best_int/nld.traineddata.gz"
};
export default defineConfig(({ mode }) => ({
  plugins: [
    svelte(),
    {
      name:"offline-scan-ocr",
      configureServer(server){
        server.middlewares.use("/ocr",(req,res,next)=>{
          const path=ocr[req.url.slice(1)];
          if(typeof path!=="string")return next();
          res.setHeader("Content-Type",path.endsWith(".js")?"application/javascript":"application/octet-stream");
          res.end(readFileSync(new URL("./node_modules/"+path,import.meta.url)))
        })
      },
      generateBundle(){
        for(const [name,path] of Object.entries(ocr))this.emitFile({type:"asset",fileName:"ocr/"+name,source:readFileSync(new URL("./node_modules/"+path,import.meta.url))})
      }
    },
    ...(mode === "platform" ? [{
      name: "supercloud-platform-assets",
      apply: "build",
      transformIndexHtml(html) {
        // Opaque iframe origins cannot load external SVG <use> references, even with CORS.
        const sprite = readFileSync(new URL("./public/blueprint/frame.svg", import.meta.url), "utf8");
        return html.replace("<body>", () => "<body>\n" + sprite);
      },
      generateBundle() {
        this.emitFile({
          type: "asset",
          fileName: "mcp-tools.json",
          source: readFileSync(new URL("./src/lib/mcp-tools.json", import.meta.url)),
        });
      },
    }] : []),
  ],
  worker: { format: "es" },
  optimizeDeps: { include: ["dxf-parser", "replicad-opencascadejs", "@mlightcad/libredwg-web"] },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
}));
