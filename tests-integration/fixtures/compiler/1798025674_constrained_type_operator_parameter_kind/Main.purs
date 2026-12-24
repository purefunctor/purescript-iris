module Main where

import Prelude

type First (a :: Show Int => Type) b = a

infixr 5 type First as :<:

type Result (a :: Show Int => Type) = Array (a :<: Int)

type Apply (f :: Show Int => Type -> Type) = f

infixr 5 type Apply as :$:

type Applied (f :: Show Int => Type -> Type) = f :$: Int
