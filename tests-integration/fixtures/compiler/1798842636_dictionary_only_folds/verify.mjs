import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.optionalText("Nothing"), "");
strictEqual(Main.optionalText({ tag: "Just", _1: "iris" }), "iris");
strictEqual(Main.resultText({ tag: "Left", _1: 7 }), "");
strictEqual(Main.resultText({ tag: "Right", _1: "value" }), "value");
throws(() => Main.optionalText({ tag: "Missing" }), /Pattern match failure/);
strictEqual(Main.applied({ tag: "Just", _1: "iris" }), "iris");
deepStrictEqual(Main.mapped(["Nothing"])([{ tag: "Just", _1: "x" }]), ["", "x"]);

const empty = Main.optionalArray("Nothing");
deepStrictEqual(empty, []);
strictEqual(Main.optionalArray("Nothing"), empty);
const values = [3, 7];
strictEqual(Main.optionalArray({ tag: "Just", _1: values }), values);
