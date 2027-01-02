-- @inline export fresh never
-- @inline export opaque never
module Lib where

import Prelude

foreign import allocate :: Int -> { index :: Int }

type Config = { nested :: { count :: Int }, token :: { index :: Int } }

fresh :: Int -> { index :: Int }
fresh _ = { index: 3 }

config :: Config
config = { nested: { count: 23 }, token: fresh 0 }

shared :: Config
shared = { nested: { count: 17 }, token: allocate 1 }

opaque :: Config
opaque = { nested: { count: 5 }, token: fresh 0 }

twice :: { q :: Int } -> Int
twice row = row.q + row.q

plus :: forall a. Semiring a => a -> a -> a
plus a b = add a b

iterate :: (Int -> Int) -> { seed :: Int } -> Int -> Int
iterate step config = go config.seed
  where
  go acc n =
    if n == 0 then acc
    else go (step acc + acc * 2 + acc * 3 + acc * 4 + acc * 5) (n - 1)
