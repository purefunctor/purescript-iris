module Main where

applied :: Int
applied = size 1
  where
  one _ = 1

  size :: forall a. a -> Int
  size value = if true then one value else other value

  other :: forall b. b -> Int
  other value = size value

abstracted :: Int
abstracted = size 1
  where
  one = \_ -> 1

  size :: forall a. a -> Int
  size value = if true then one value else other value

  other :: forall b. b -> Int
  other value = size value
