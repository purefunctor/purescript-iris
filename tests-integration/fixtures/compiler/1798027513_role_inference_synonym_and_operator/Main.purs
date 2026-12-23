module Main where

data Phantom a = Phantom

foreign import data Nominal :: Type -> Type

type Swap a b = Phantom b -> Nominal a

type Apply f = f

data Both a b = Both (Phantom a) (Nominal b)

infixr 6 type Both as /\

data OverSynonym a b = OverSynonym (Swap a b)

data OverSaturated a b = OverSaturated (Apply Phantom a) (Apply Nominal b)

data OverOperator a b = OverOperator (a /\ b)
