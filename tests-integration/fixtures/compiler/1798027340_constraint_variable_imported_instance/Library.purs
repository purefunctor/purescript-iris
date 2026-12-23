module Library where

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

data Pair :: Constraint -> Type -> Constraint -> Type
data Pair c a d = Pair (c => Int) a (d => Int)

class Name a where
  name :: a -> Int

instance c => Name (Dict c) where
  name (Dict inner) = inner

class Names a where
  names :: a -> Array Int

instance (d, Name a, c) => Names (Pair c a d) where
  names (Pair first a second) = [ first, name a, second ]
