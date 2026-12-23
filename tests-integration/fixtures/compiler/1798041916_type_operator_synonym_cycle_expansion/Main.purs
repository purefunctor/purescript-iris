module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Loop :: Type -> Type -> Type
type Loop a b = Proxy (Int ? Int)

infixl 4 type Loop as ?

data Use = Use (Int ? Int)
