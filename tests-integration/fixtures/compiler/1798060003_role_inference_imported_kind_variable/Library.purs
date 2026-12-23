module Library where

foreign import data Indexed :: forall k. k -> Type

data SameKind :: forall k. k -> k -> Type
data SameKind a b = SameKind

data Inferred a = Inferred (forall b. SameKind a b -> Indexed b)
