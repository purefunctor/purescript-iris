module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Witness :: forall k (a :: k). Proxy a

type Later r = forall k f (a :: k). f (Witness :: Proxy a) -> r

data Data :: Later (Later Type)
data Data x y = End | Data (Data x y)

newtype Newtype :: Later (Later Type)
newtype Newtype x y = Newtype (Proxy (Newtype x y))
