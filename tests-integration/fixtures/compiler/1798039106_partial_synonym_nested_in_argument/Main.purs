module Main where

type Three a b c = a
infixl 6 type Three as +++

type Const :: Type -> Type -> Type
type Const a b = a

data Pair a b = Pair
infixr 5 type Pair as \/

type InData = Const Int (Pair (Three Int Int) String)

type InOperator = Const Int (Int +++ Int \/ String)

type InRecord = Const Int { field :: Three Int Int }

type InFunction = Const Int (Int -> Three Int Int)

type InForall = Const Int (forall a. Three a a)
