module Main where

data Dict :: Constraint -> Type
data Dict c = Dict

class Value a where
  value :: a

need :: forall (c :: Constraint). c => Dict c -> Int
need _ = 0

withGivens :: forall (c :: Constraint) (d :: Constraint) a. Value a => d => Dict c -> a -> Dict d -> Int
withGivens dict _ _ = need dict

needTwice :: forall (c :: Constraint). c => c => Dict c -> Int
needTwice _ = 0

reportOnce :: forall (c :: Constraint). Dict c -> Int
reportOnce dict = needTwice dict

needBoth :: forall (c :: Constraint) (d :: Constraint). c => d => Dict c -> Dict d -> Int
needBoth _ _ = 0

reportSolvedOnce :: forall (c :: Constraint). Dict c -> Int
reportSolvedOnce dict = needBoth dict dict
