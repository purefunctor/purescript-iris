module Main where

import Prelude

import Iris.Effect (Environment, Services)

type RecordTail (row :: Show Int => Row Type) = { | row }

environment :: forall (services :: Show Int => Services). Environment services -> Int
environment _ = 1

newtype Derived (field :: Show Int => Type) = Derived field

derive newtype instance Show (Derived field)
