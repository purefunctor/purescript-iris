module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

records :: forall r. { a :: Int | r } -> { b :: Int | r } -> Int
records _ _ = 0

arrays :: forall r. Array { a :: Int | r } -> Array { b :: Int | r } -> Int
arrays _ _ = 0

joined :: forall r s. { p :: Proxy r, a :: Int | r } -> { p :: Proxy s, b :: Int | s } -> Int
joined _ _ = 0

testRecords x = records x x
testArrays x = arrays x x
testJoined x = joined x x
