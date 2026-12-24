import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const both = '[1]["a"]';
assert.equal(Main.inCase(), both);
assert.equal(Main.inLet(), both);
assert.equal(Main.inGuard(), both);
assert.equal(Main.nested(), '[[],[1]][[],["a"]]');
assert.equal(Main.recordField(), `${both}1`);
assert.equal(Main.wholeRecord(), `${both}1`);
assert.equal(Main.functionResult(), both);
assert.equal(Main.synonym(), both);
assert.equal(Main.otherStatement(), `${both}1`);
assert.equal(Main.localAdo(), `${both}1[]`);
assert.equal(Main.twoForalls(), both);
assert.equal(Main.writtenToCell(), both);
assert.equal(Main.writtenToOuterCell(), `${both}0`);
assert.equal(Main.writtenInLocalAdo(), `${both}0`);
assert.equal(Main.kindSynonym(), both);
