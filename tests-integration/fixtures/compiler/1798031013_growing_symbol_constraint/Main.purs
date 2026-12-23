module Main where

import Prim.Int (class Add)
import Prim.Symbol (class Append)

data Proxy :: Symbol -> Type
data Proxy s = Proxy

class C (s :: Symbol) where
  c :: Proxy s -> Int

instance (Append s "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz" t, C t) => C s where
  c _ = 0

test :: Int
test = c (Proxy :: Proxy "")

class Countdown (n :: Int)

instance Countdown 0
else instance (Add m 1 n, Countdown m) => Countdown n

data Pair a b = Pair a b

besideFinite :: Pair Int Int
besideFinite = Pair (countdown (Number :: Number 100)) (c (Proxy :: Proxy "beside"))
  where
  countdown :: forall n. Countdown n => Number n -> Int
  countdown _ = 0

data Number :: Int -> Type
data Number n = Number
