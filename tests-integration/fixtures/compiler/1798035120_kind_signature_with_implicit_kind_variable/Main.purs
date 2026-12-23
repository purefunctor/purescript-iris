module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Tree :: forall f a. f a -> Type
data Tree x = Leaf (Proxy x) | Node (Forest x)

data Forest :: forall f a. f a -> Type
data Forest x = Nil | Cons (Tree x) (Forest x)
