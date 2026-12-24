module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

forbiddenTwo :: forall a b. Fail (Beside (Quote a) (Beside (Text " and ") (Quote b))) => a -> b -> Int
forbiddenTwo _ _ = 0

pick :: forall a b. a -> b -> b
pick _ y = y

f y = if true then f y else pick (g y) (f y)

g x = forbiddenTwo x (f x)
