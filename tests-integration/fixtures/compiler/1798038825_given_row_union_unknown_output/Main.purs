module Main where

import Prim.Row (class Cons, class Union)

data P (r :: Row Type) = P

needCons :: forall r t. Cons "z" Int r t => P r -> P t -> Int
needCons _ _ = 0

unknownOutput :: forall l r t. Union (x :: Int | l) r t => P t -> Int
unknownOutput q = needCons (P :: P (x :: Int)) q

unknownOutputInField :: forall l r s t. Union (x :: Int | l) r t => Cons "w" (P s) () (w :: P t) => P s -> Int
unknownOutputInField q = needCons (P :: P (x :: Int)) q

unknownOutputWithLabel :: forall l r t. Union (x :: Int, z :: Int | l) r t => P t -> Int
unknownOutputWithLabel q = needCons P q
