module Main where

import Prelude

import Type.Proxy (Proxy)

data First :: forall (a :: Show Int => Type). Proxy a -> Type
data First p = First (Proxy a) (Second Int)

data Second :: (Show Int => Type) -> Type
data Second b = Second (forall (p :: Proxy Int). First p)
