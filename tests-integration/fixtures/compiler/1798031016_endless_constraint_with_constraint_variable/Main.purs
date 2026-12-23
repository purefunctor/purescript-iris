module Main where

data Dict :: Constraint -> Type
data Dict c = Dict

data T :: Constraint -> Type -> Type
data T c a = T

class First a where
  first :: a -> Int

class Second a

instance (c, Second (T c a)) => First (T c a) where
  first _ = 0

instance First (T c (T c a)) => Second (T c a)

class Name a where
  name :: a -> Int

instance c => Name (Dict c) where
  name _ = 0

endless :: forall (c :: Constraint). T c Int -> Int
endless value = first value

missing :: forall (c :: Constraint). Dict c -> T c Int -> Array Int
missing dict value = [ name dict, first value ]
