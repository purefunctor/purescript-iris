module Main where

data K :: Type -> Type
data K a = K

needAny :: forall (c :: Constraint). c => Int
needAny = 1

ambiguous :: forall (d :: Constraint). d => K (d => Int) -> Int
ambiguous _ = needAny
