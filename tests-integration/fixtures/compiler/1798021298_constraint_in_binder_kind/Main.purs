module Main where

import Prelude

import Type.Proxy (Proxy(..))

data Data (a :: Show Int => Type) = Data

class Class (a :: Show Int => Type) where
  member :: Proxy a

value :: forall (a :: Show Int => Type). Proxy a
value = Proxy
