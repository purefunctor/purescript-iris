import assert from 'node:assert/strict';
import { observed } from './output/Main/index.js';

assert.deepStrictEqual(observed, ['Empty', 'Point 1', 'Line 2 3', 'Named line', 'Full']);
