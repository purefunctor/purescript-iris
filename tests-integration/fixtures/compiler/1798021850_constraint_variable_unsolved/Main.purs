module Main where

data Dict :: Constraint -> Type
data Dict c = Dict

data Captured :: Constraint -> Type
data Captured c = Captured (c => Int)

need :: forall (c :: Constraint). c => Dict c -> Int
need _ = 0

useFunction :: forall (c :: Constraint). Dict c -> Int
useFunction dict = need dict

useArgument :: forall (c :: Constraint). Dict c -> (c => Int) -> Int
useArgument _ value = value

usePattern :: forall (c :: Constraint). Captured c -> Int
usePattern (Captured value) = value

needApplied :: forall (c :: Type -> Constraint) a. c a => Dict (c a) -> Int
needApplied _ = 0

useApplied :: forall (c :: Type -> Constraint) a. Dict (c a) -> Int
useApplied dict = needApplied dict

useInferred dict = need dict
