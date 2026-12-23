module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Uses :: Inferred Int -> Inferred Array -> Type
data Uses x y = Uses

data Inferred a = Inferred (Proxy Middle)

data Middle :: Last Int -> Type
data Middle a = Middle

data Last :: Type -> Type
data Last a = Last (forall (x :: Inferred Int) (y :: Inferred Array). Uses x y)
