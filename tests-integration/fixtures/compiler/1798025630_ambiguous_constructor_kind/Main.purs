module Main where

data Proxy a = Proxy

data Ambiguous = First (Proxy Proxy) | Second (forall z. Int) (Proxy ())

newtype Wrapped = Wrapped { field :: Proxy Proxy }

data Generalised a = Generalised (Proxy a)

data Annotated = Annotated (Proxy (Proxy :: Type -> Type)) (forall (z :: Type). Int)

data Quantified = Quantified (forall k (a :: k). Proxy a)
