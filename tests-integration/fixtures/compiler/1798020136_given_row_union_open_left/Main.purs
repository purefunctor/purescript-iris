module Main where

import Prim.Row (class Cons, class Union)

data P (r :: Row Type) = P

needCons :: forall r t. Cons "z" Int r t => P r -> P t -> Int
needCons _ _ = 0

unionHasExtraFields :: forall l r t. Union (x :: Int | l) r (x :: Int, y :: String | t) => P (y :: String) -> P t -> Int
unionHasExtraFields p q = needCons p q

leftHasExtraFields :: forall l r t. Union (x :: Int, y :: String | l) r (x :: Int | t) => P (y :: String) -> P t -> Int
leftHasExtraFields p q = needCons p q

chainedUnion :: forall l r s u. Union (x :: Int, y :: String | l) r u => Union (x :: Int) s u => P (y :: String) -> P s -> Int
chainedUnion p q = needCons p q

chainedCons :: forall l r s t. Union (x :: Int, y :: Int | l) r t => Cons "x" Int s t => P s -> Int
chainedCons q = needCons (P :: P (y :: Int)) q
