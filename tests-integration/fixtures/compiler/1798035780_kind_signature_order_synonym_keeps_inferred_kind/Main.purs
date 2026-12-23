module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data X :: S -> Type
data X a = X

type S :: Type
type S = Z

data W a = W (Proxy X)

data Z :: Type
data Z = Z (W Int)

data User = User (Proxy W)
