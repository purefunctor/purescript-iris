module Main where

import Prim.Coerce (class Coercible)

co :: forall a b. Coercible a b => a -> b
co x = co x

pong :: Int -> Int -> Int
pong a _ = a

apply n = conv (pong n n)

conv y = pong (co y) (apply 0)
