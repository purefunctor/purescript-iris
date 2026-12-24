module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (Maybe(..))
import Effect.Ref (Ref)

foreign import newRef :: forall a. a -> Ref a

decode = go
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

parenthesized = (go)
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

doBlock = do
  let
    fallback = const Nothing

    go :: forall a. a -> Maybe a
    go value = fallback value
  go

nestedLet = let size = 1 in go
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

alias = other
  where
  fallback = const Nothing

  other = go

  go :: forall a. a -> Maybe a
  go value = fallback value

functionBody :: Unit -> Int
functionBody _ = Array.length (single unit 1)
  where
  single _ = go
    where
    empty = identity []

    go :: forall a. a -> Array a
    go value = empty <> [ value ]

unsoundCell = poly
  where
  cell = newRef Nothing

  poly :: forall a. Ref (Maybe a)
  poly = cell

escapingSigned :: forall a. a -> Maybe a
escapingSigned = go
  where
  fallback = const Nothing

  go :: forall b. b -> Maybe b
  go value = fallback value

escapingApplied = go 1
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

escapingAnnotated = (go :: forall a. a -> Maybe a)
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

escapingLocalValue :: Unit -> Maybe Int
escapingLocalValue _ = value 1
  where
  value = go
    where
    fallback = const Nothing

    go :: forall a. a -> Maybe a
    go item = fallback item

escapingPattern = go
  where
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value

  { size: _ } = { size: 1 }

escapingConstrained = (go :: Int -> Maybe Int)
  where
  fallback = const Nothing

  go :: forall a. Show a => a -> Maybe a
  go value = if show value == "" then fallback value else Just value
