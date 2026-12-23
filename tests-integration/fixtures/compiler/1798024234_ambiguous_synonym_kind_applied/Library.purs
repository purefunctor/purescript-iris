module Library where

type K = forall z. Type -> Type

foreign import data S :: K
