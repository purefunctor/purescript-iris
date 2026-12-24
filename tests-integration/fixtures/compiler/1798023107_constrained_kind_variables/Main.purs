module Main where

class C a

instance C Int

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Wrap a = Wrap (Proxy a)

direct :: forall (t :: C Int => Type). Proxy t
direct = Proxy

wrapped :: forall (t :: C Int => Type). Wrap t
wrapped = Wrap Proxy
