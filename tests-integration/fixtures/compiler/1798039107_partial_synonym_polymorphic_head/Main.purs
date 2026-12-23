module Main where

type Three :: Type -> Type -> Type -> Type
type Three a b c = a

type Const :: forall k. Type -> k -> Type
type Const a b = a

foreign import data Any :: forall k. k

foreign import data Result :: forall k. (Type -> Type) -> k
infixl 5 type Result as ??

prefix :: Const Int (Any (Three Int Int))
prefix = 1

variable :: forall (f :: forall k. k). Const Int (f (Three Int Int))
variable = 1

right :: Const Int (Array ?? Three Int Int)
right = 1

left :: Const Int (Three Int Int ?? Int)
left = 1
