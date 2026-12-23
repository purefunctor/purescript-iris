module Main where

import Safe.Coerce (coerce)

data Pair a b = Pair a b

data Apply f = Apply (f Int)

newtype Age = Age Int

accepted :: Apply (Pair Int) -> Apply (Pair Age)
accepted = coerce
