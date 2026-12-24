module Main where

import Prelude

import Data.Array as Array

ignoredParameter :: Unit -> Int
ignoredParameter _ = size 1 + size "a"
  where
  one _ = 1

  size :: forall a. a -> Int
  size value = one value

lambda :: Unit -> Int
lambda _ = size 1 + size "a"
  where
  one = \_ -> 1

  size :: forall a. a -> Int
  size value = one value

literal :: Unit -> Int
literal _ = Array.length (single 1)
  where
  none = []

  single :: forall a. a -> Array a
  single value = none <> [ value ]

matched :: Unit -> Int
matched _ = case \_ -> 1 of
  one -> let
    size :: forall a. a -> Int
    size value = one value
    in size 1 + size "a"

recursiveGroup :: Unit -> Int
recursiveGroup _ = size 1 + size "a"
  where
  one _ = 1

  size :: forall a. a -> Int
  size value = if true then one value else other 1

  other value = size (value + 1)

annotatedBody :: Unit -> Int
annotatedBody _ = size 1 + size "a"
  where
  one _ = 1

  size = (\value -> if true then one value else other value) :: forall a. a -> Int

  other :: forall b. b -> Int
  other value = size value

ignoredPeerParameter :: Unit -> Int
ignoredPeerParameter _ = size 1 + size "a"
  where
  one _ = if true then 1 else size 1

  size :: forall a. a -> Int
  size value = one value

unusedWildcard :: Unit -> Int
unusedWildcard _ = 1
  where
  identity :: forall a. a -> _
  identity value = value
