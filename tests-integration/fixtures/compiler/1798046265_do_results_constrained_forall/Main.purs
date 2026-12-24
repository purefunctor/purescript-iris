module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

bind :: Int -> (Int -> (forall a. a -> Int)) -> Offset => (forall a. a -> Int)
bind value next = \argument -> next value argument

discard :: Int -> (Int -> (forall a. a -> Int)) -> Offset => (forall a. a -> Int)
discard value next = \argument -> next value argument

constant :: forall a. a -> Int
constant _ = 4

bound :: Int -> Int
bound = do
  first <- 1
  second <- 2
  constant

discarded :: Int -> Int
discarded = do
  1
  2
  constant
