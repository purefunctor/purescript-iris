module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

identity :: forall a. a -> a
identity value = value

polymorphic :: (forall a. a -> a) -> Int -> Int
polymorphic function value = function value

constrained :: (Offset => Int) -> Int -> Array Int
constrained value other = [value, other]

withIdentity :: ((forall a. a -> a) -> Int) -> Int -> Int
withIdentity continue _ = continue identity

withOffset :: ((Offset => Int) -> Array Int) -> Array Int
withOffset continue = continue offset

infixOperand :: Int
infixOperand = (\function -> function `polymorphic` 1) `withIdentity` 2

blockOperand :: Array Int
blockOperand = withOffset do \value -> value `constrained` 1
