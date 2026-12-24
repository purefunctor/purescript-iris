module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

constant :: forall a. Offset => a -> Int
constant _ = offset

select :: forall a. Int -> Int -> Offset => a -> Int
select _ _ = constant

polymorphic :: (forall a. a -> Int) -> Int -> Int
polymorphic function value = function value

infixl 5 polymorphic as #
infixl 5 select as %

backticks :: Int
backticks = constant `polymorphic` 1

operators :: Int
operators = 1 % 2 # 3
