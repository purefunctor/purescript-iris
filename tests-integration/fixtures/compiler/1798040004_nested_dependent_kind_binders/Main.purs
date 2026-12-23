module Main where

type K r = forall k (a :: k). Proxy a -> r

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Same :: forall k (a :: k). Proxy a -> Proxy a -> Type
data Same p q = Same

data DifferentKinds :: K (K Type)
data DifferentKinds p q = DifferentKinds (Same p q)

data SameKinds :: K (K Type)
data SameKinds p q = SameKinds (Same p p) (Same q q)
