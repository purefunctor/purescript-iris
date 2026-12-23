module Main where

type K = forall (k :: Type). Type

type U :: K
type U = Int

g :: U -> U
g x = let h = (\y -> y) in h x
