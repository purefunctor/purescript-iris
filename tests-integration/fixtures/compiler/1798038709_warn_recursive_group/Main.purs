module Main where

import Prim.TypeError (class Warn, Beside, Doc, Quote, Text)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

warnedPair :: forall a b. Warn (Beside (Quote a) (Beside (Text " and ") (Quote b))) => a -> b -> Int
warnedPair _ _ = 0

mutualFirst x y = warnedPair x (mutualSecond x y)

mutualSecond x y = case mutualFirst x y of
  _ -> y

single x = case warnedPair x x of
  0 -> 0
  _ -> single x

determined x = case warnedPair x "text" of
  0 -> 0
  _ -> determined 0

message :: forall (message :: Doc). Warn message => Proxy message -> Int
message _ = 0

messageVariable proxy = case message proxy of
  0 -> 0
  _ -> messageVariable proxy
