module Main where

data Declared a = Declared a

type role Declared nominal

foreign import data Foreign :: Type -> Type

data OverDeclared a = OverDeclared (Declared a)

data OverForeign a = OverForeign (Foreign a)

newtype OverRecord a = OverRecord { field :: Int -> Array (Foreign a) }
