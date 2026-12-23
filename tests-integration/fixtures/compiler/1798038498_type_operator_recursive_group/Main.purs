module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Box a = Box a

data Apply :: forall k. (k -> Type) -> k -> Type
data Apply f a = Apply (f ? a) (Box ? Int) (Proxy ? "a")

infixl 4 type Apply as ?

apply :: Proxy ? "a" -> Apply Proxy "a"
apply (Apply a _ _) = a
