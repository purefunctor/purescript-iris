module Main where

data Effect a = Effect

data Maybe a = Nothing | Just a

type Transform = forall b. Maybe (b -> b)

type Settings = { transform :: Transform, size :: Int }

swap :: forall a. Effect (a -> a)
swap = Effect

lambdaBody :: Int -> Effect (forall a. a -> a)
lambdaBody = \_ -> swap

letBody :: Int -> Effect (forall a. a -> a)
letBody _ = let size = 1 in swap

nestedBodies :: Int -> Int -> Effect (forall a. a -> a)
nestedBodies = \_ -> let size = 1 in \_ -> swap

localLambdaBody :: Int -> Int
localLambdaBody size = size
  where
  local :: Int -> Effect (forall a. a -> a)
  local = \_ -> swap

updateBody :: Transform -> Settings -> Settings
updateBody f = \y -> y { transform = f }
