module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

class Render a where
  render :: a -> String

instance Render Int where
  render _ = "int"

constrained :: (Offset => Int) -> Int -> Array Int
constrained value other = [value, other]

polymorphic :: (forall a. Render a => a -> String) -> Int -> String
polymorphic function value = function value

unconstrained :: Array Int
unconstrained = 3 `constrained` 1

monomorphic :: String
monomorphic = (\_ -> "constant") `polymorphic` 1
