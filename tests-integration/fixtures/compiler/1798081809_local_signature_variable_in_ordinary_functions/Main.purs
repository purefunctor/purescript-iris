module Main where

import Prelude

import Data.Array as Array

helper :: Array Int
helper = keep [ 1, 2 ]
  where
  twice values = Array.reverse (Array.reverse values)

  keep :: forall a. Array a -> Array a
  keep values = twice values

chain :: Array Int
chain = keep [ 1, 2 ]
  where
  once = \values -> Array.reverse values
  thrice values = once (once (once values))

  keep :: forall a. Array a -> Array a
  keep values = thrice values

usesConcreteVariable :: Int -> Int
usesConcreteVariable size = keep "text"
  where
  measure _ = size

  keep :: forall a. a -> Int
  keep value = measure value

mutuallyRecursive :: Array Int
mutuallyRecursive = keep [ 1, 2, 3 ]
  where
  dropOdd count values = if count == 0 then values else dropEven (count - 1) (Array.drop 1 values)
  dropEven count values = if count == 0 then values else dropOdd (count - 1) values

  keep :: forall a. Array a -> Array a
  keep values = dropOdd 3 values

callsSignature :: Int
callsSignature = size [ 1, 2, 3 ]
  where
  rest values = size (Array.drop 1 values)

  size :: forall a. Array a -> Int
  size values = if Array.null values then 0 else 1 + rest values

usedInSignedFunction :: Int
usedInSignedFunction = count 1 + size [ 1 ]
  where
  measure values = Array.length values

  count :: Int -> Int
  count value = value + measure []

  size :: forall a. Array a -> Int
  size values = measure values
