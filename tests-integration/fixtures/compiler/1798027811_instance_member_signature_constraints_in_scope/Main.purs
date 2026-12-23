module Main where

class Value a where
  value :: a -> Int

class Handler a where
  handle :: forall left. Value left => a -> left -> Int

instance Handler Int where
  handle :: forall element. Value element => Int -> element -> Int
  handle _ _ = value "text"
