module Main where

type Three :: Type -> Type -> Type -> Type
type Three a b c = a

type Const :: forall k. Type -> k -> Type
type Const a b = a

type Id :: forall k. k -> k
type Id a = a

variable :: forall f. Const Int (f (Three Int Int))
variable = 1

data User = User (Const Int (Group (Three Int Int)))

data Group f = Group User

data OperatorUser = OperatorUser (Const Int (Three Int Int %% Int))

data OperatorGroup f a = OperatorGroup OperatorUser

infixl 5 type OperatorGroup as %%

class GroupClass f where
  groupClass :: f Int -> ClassUser

data ClassUser = ClassUser (Const Int (GroupClass (Three Int Int) => Int))

kept :: forall f. Id (f (Three Int Int)) -> Int
kept _ = 1

annotated :: forall (f :: (Type -> Type) -> Type). Const Int (f (Three Int Int))
annotated = 1
