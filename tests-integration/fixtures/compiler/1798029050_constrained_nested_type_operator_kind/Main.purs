module Main where

import Prelude

type First (a :: Show Int => Type) b = a

infixl 5 type First as :<:

data Pair a b = Pair a b

infixl 5 type Pair as :+:

type Nested (a :: Show Int => Type) = a :<: Int :+: Int
