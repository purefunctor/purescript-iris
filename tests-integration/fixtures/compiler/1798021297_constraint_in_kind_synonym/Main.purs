module Main where

import Prelude

type Constrained = Show Int => Type

type Returns a = Show Int => a

type Ignores :: Type -> Type
type Ignores a = Type

foreign import data Direct :: Constrained

foreign import data Nested :: Constrained -> Type

foreign import data Applied :: Returns Type

foreign import data Ignored :: Ignores Constrained -> Type
