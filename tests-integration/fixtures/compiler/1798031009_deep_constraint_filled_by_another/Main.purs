module Main where

import Prim.Int (class Add)

data Z

data S :: Type -> Type
data S a = S

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

class Build (n :: Int) a | n -> a

instance Build 0 Z
else instance (Add m 1 n, Build m a) => Build n (S a)

build :: forall n a. Build n a => Proxy n -> Proxy a
build _ = Proxy

class End

class Walk (n :: Int) a b | n -> b

instance End => Walk 0 Z Z
else instance Walk 0 a b => Walk 0 (S a) b
else instance (Add m 1 n, Walk m a b) => Walk n a b

walk :: forall n a b. Walk n a b => Proxy n -> Proxy a -> Int
walk _ _ = 0

test :: Int
test = walk (Proxy :: Proxy 1100) (build (Proxy :: Proxy 300))
