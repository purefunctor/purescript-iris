module Main where

import Prim.Int (class Add)
import Prim.Row (class Union)

data Proxy :: Int -> Type
data Proxy n = Proxy

class Loop a

instance Loop a => Loop a

class Double (n :: Int) (r :: Row Type)

instance Loop (Record r) => Double 0 r
else instance (Add m 1 n, Union r r s, Double m s) => Double n r

class Countdown (n :: Int) where
  countdown :: Proxy n -> Int

instance Double 14 (a :: Int) => Countdown 0 where
  countdown _ = 0
else instance (Add m 1 n, Countdown m) => Countdown n where
  countdown _ = 0

test :: Int
test = countdown (Proxy :: Proxy 1000)
