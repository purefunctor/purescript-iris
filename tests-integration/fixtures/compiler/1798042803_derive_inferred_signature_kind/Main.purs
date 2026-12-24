module Main where

import Prelude

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Tree :: forall q. Proxy q -> Type -> Type
data Tree p a = Leaf | Node (Tree p a) a (Tree p a)

derive instance Functor (Tree p)
derive instance Eq a => Eq (Tree p a)
