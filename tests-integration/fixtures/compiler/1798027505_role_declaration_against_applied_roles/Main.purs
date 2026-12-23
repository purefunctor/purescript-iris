module Main where

data Phantom a = Phantom

foreign import data Nominal :: Type -> Type

data Accepted a = Accepted (Phantom a)

type role Accepted phantom

data Rejected a = Rejected (Nominal a)

type role Rejected representational
