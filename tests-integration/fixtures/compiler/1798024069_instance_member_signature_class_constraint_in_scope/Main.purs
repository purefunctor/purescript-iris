module Main where

class Missing a where
  missing :: a

class Handler a where
  handle :: Missing Int => a -> Int

instance Handler Int where
  handle :: Int -> Int
  handle _ = missing
