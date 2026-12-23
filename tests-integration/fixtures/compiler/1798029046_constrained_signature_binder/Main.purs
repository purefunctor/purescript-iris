module Main where

import Prelude

import Type.Proxy (Proxy(..))

data Data :: forall (a :: Show Int => Type). Proxy a -> Type
data Data p = Data (Proxy a)

value :: forall (p :: Proxy Int). Data p
value = Data Proxy

type Synonym :: forall (a :: Show Int => Type). Proxy a -> Type
type Synonym p = Proxy a

synonym :: forall (p :: Proxy Int). Synonym p
synonym = Proxy

data Annotated :: forall (a :: Show Int => Type). Proxy a -> Type
data Annotated (p :: Proxy a) = Annotated
