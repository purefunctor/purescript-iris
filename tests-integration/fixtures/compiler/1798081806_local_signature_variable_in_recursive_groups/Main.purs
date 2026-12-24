module Main where

import Data.Maybe (Maybe(..))
import Effect.Ref (Ref)

foreign import newRef :: forall a. a -> Ref a
foreign import exchange :: forall a. Ref (Maybe a) -> a -> a

keep :: forall a b. a -> b -> a
keep value _ = value

recursive :: Int -> Int
recursive size = size
  where
  first value = second value

  second :: forall a. a -> Int
  second value = first value

sharedCell = keep (newRef Nothing) (\_ -> exchanges)

exchanges :: Int -> { first :: Int, second :: String }
exchanges _ = { first: swap 1, second: swap "text" }
  where
  swap :: forall a. a -> a
  swap value = exchange sharedCell value

annotatedBody :: Int
annotatedBody = keep (inner 1) (inner "text")
  where
  cell = newRef Nothing

  inner = (\value -> innerPeer value) :: forall a. a -> a

  innerPeer value = keep (exchange cell value) (\_ -> inner value)

localGroup :: Int
localGroup = 1
  where
  inner :: forall a. a -> a
  inner value = innerPeer value

  innerPeer value = keep value (\_ -> inner value)

unsignedPeer :: Int
unsignedPeer = size 1
  where
  one _ = 1

  size :: forall a. a -> Int
  size value = if true then one value else other value

  other value = size value
