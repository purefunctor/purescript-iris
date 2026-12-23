module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

forbiddenTwo :: forall a b. Fail (Beside (Quote a) (Beside (Text " and ") (Quote b))) => a -> b -> Int
forbiddenTwo _ _ = 0

pick :: forall a b. a -> b -> b
pick _ y = y

g y = if true then g y else pick (f y) (g y)

f x = forbiddenTwo x (g x)
