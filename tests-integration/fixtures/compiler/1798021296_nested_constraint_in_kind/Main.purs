module Main where

import Prelude

import Type.Proxy (Proxy)

foreign import data Argument :: (Show Int => Type) -> Type

foreign import data Result :: Type -> Show Int => Type

foreign import data Applied :: Proxy (Show Int => Type) -> Type

foreign import data Field :: { field :: Show Int => Type } -> Type

foreign import data Binder :: forall (a :: Show Int => Type). Proxy a -> Type
