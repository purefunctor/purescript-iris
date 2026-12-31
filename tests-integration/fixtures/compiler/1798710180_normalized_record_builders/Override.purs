-- @inline Record.Builder.buildFromScratch never
-- @inline Record.Unsafe.Union.unsafeUnionFn never
-- @inline export withSource arity=2
module Override where

import Library as Library
import Record as Record
import Record.Builder (build, buildFromScratch)

options :: Int -> { port :: Int }
options n = buildFromScratch (Library.options n)

merged :: Int -> { x :: Int, y :: Int }
merged n = Record.merge (build (Library.withY n) { x: 3 }) { y: 5 }

withLiteral :: ({ x :: Int, y :: Int } -> Int) -> Int -> Int
withLiteral k n = k (build (Library.withY 8) { x: n })

withSource :: ({ x :: Int, y :: Int } -> Int) -> { x :: Int } -> Int
withSource k source = k (build (Library.withY 8) source)
