module Main where

type Labelled = (x :: Int)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Indexed :: Row Type -> Type
foreign import data Item :: Indexed Labelled

type Wrap :: forall k. k -> Type
type Wrap a = Proxy a

foreign import data Holder :: Type -> Type
foreign import data Held :: Holder (Wrap Item)

class Argument a
class Nested a
class Variable (a :: Indexed (x :: Int))
class Annotated (a :: Indexed Labelled)

instance Argument (Proxy Item)
instance Nested (Proxy Held)
instance Variable a
instance Annotated (Item :: Indexed Labelled)
