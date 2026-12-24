module Main where

data ST h a = ST a

data Ref h = Ref

new :: forall h. ST h (Ref h)
new = ST Ref

run :: forall a. (forall h. ST h a) -> Int -> a
run (ST value) _ = value

second :: forall a. a -> Int -> Int
second _ value = value

escaped :: Int
escaped = new `run` 1 `second` 2
