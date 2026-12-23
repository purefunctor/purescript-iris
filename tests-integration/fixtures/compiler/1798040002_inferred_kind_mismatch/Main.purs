module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Same :: forall k (q :: k). k -> Proxy q -> Type
data Same a p = Same

data Data :: forall k q. k -> Proxy q -> Type
data Data a p = Data (Same a p)

type Synonym :: forall k q. k -> Proxy q -> Type
type Synonym a p = Same a p

class Class :: forall k q. k -> Proxy q -> Constraint
class Class a p where
  member :: Same a p
