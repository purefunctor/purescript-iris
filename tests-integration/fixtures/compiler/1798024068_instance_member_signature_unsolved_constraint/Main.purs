module Main where

class Missing a where
  missing :: a

class Handler a where
  handle :: a -> Int

instance Handler Int where
  handle :: Missing Int => Int -> Int
  handle _ = missing
