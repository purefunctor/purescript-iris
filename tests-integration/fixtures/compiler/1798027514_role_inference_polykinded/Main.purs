module Main where

data Phantom :: forall k. k -> Type
data Phantom a = Phantom

foreign import data Nominal :: forall k. k -> Type

data Apply :: forall k. (k -> Type) -> k -> Type
data Apply f a = Apply (f a)

data OverPhantom :: Type -> (Type -> Type) -> Type
data OverPhantom a f = OverPhantom (Phantom a) (Phantom f)

data OverNominal :: Type -> (Type -> Type) -> Type
data OverNominal a f = OverNominal (Nominal a) (Nominal f)

data OverApply f a = OverApply (Apply f a)
