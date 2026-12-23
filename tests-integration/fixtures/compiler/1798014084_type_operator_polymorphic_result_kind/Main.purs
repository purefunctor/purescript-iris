module Main where

foreign import data Poly :: Type -> Type -> forall k. k -> Type
foreign import data Take :: (Type -> Type) -> (Symbol -> Type) -> Type

infixl 6 type Poly as <+>
infixl 4 type Take as <^>

type Prefix = Take (Poly Int Int) (Poly Int Int)
type Operator = Int <+> Int <^> Int <+> Int
