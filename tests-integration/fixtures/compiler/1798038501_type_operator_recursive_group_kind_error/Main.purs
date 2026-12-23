module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Apply :: forall k. (k -> Type) -> k -> Type
data Apply f a = Apply (Int ? Int) (Proxy ? "a")

infixl 4 type Apply as ?
