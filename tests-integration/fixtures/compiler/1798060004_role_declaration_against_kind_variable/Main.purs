module Main where

foreign import data Indexed :: forall k. k -> Type

data Explicit k = Explicit (forall (a :: k). Indexed a)

type role Explicit phantom
