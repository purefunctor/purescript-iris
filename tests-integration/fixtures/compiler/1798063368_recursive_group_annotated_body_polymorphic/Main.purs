module Main where

import Prelude

keep :: forall a b. a -> b -> a
keep value _ = value

zeta = (\x -> keep x (start 0)) :: forall a. a -> a

start :: Int -> Boolean
start n = zeta true && zeta n == 0
