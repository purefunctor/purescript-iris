module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Poly = forall k. k -> Type

type Unsaturated :: Poly
type Unsaturated = Proxy

type Saturated :: Poly
type Saturated a = Proxy a

unsaturated :: Unsaturated Int
unsaturated = Proxy

saturated :: Saturated Int
saturated = Proxy

higher :: Saturated Array
higher = Proxy
