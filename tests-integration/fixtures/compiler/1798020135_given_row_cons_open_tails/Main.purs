module Main where

import Prim.Row (class Cons)

data P (r :: Row Type) = P

class C (r :: Row Type)

need :: forall r. C r => P r -> Int
need _ = 0

tailHasExtraFields :: forall r t. Cons "x" Int r (x :: Int, y :: String | t) => C (y :: String | t) => P r -> Int
tailHasExtraFields p = need p

tailMissingExtraFields :: forall r t. Cons "x" Int r (x :: Int, y :: String | t) => C t => P (y :: String | r) -> Int
tailMissingExtraFields p = need p

rowHasExtraFields :: forall r t. Cons "x" Int (y :: String | r) (x :: Int | t) => C (y :: String | r) => P t -> Int
rowHasExtraFields p = need p

rowMissingExtraFields :: forall r t. Cons "x" Int (y :: String | r) (x :: Int | t) => C r => P (y :: String | t) -> Int
rowMissingExtraFields p = need p
