module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Eql :: forall k. k -> k -> Type
foreign import data Q :: Type -> Type
foreign import data AnyQ :: forall (a :: Type). Q a

type E r = forall a (b :: Type). Eql a (AnyQ :: Q b) -> r

data Twice :: E (E Type)
data Twice x y = Twice (Twice x y)
