import * as esbuild from "esbuild";
import * as rolldown from "rolldown";

const entry = process.argv[2];
const mangle = entry === "verify.mjs";

await rolldown.build({
  input: entry,
  platform: "node",
  output: {
    dir: ".",
    entryFileNames: "rolldown.mjs",
    chunkFileNames: "rolldown-[hash].mjs",
    format: "esm",
    minify: { mangle },
  },
});

await esbuild.build({
  entryPoints: [entry],
  platform: "node",
  bundle: true,
  splitting: true,
  outdir: ".",
  entryNames: "esbuild",
  chunkNames: "esbuild-[hash]",
  outExtension: { ".js": ".mjs" },
  format: "esm",
  minifyIdentifiers: mangle,
  minifySyntax: true,
  minifyWhitespace: true,
});
