module Main where

import Prelude

import Data.Maybe (Maybe(..))

branch flag = if flag then Just else let
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value
  in go

nestedBranch flag other = if flag then Just else if other then Just else let
  fallback = const Nothing

  go :: forall a. a -> Maybe a
  go value = fallback value
  in go

nestedCase flag other = if flag then Just else case other of
  true -> Just
  false -> go
    where
    fallback = const Nothing

    go :: forall a. a -> Maybe a
    go value = fallback value
