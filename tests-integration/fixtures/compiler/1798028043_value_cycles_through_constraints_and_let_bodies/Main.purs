module Main where

class Render a where
  render :: a -> Int

constrainedAlpha :: forall a. Render a => a -> Int
constrainedAlpha = constrainedBeta

constrainedBeta :: forall a. Render a => a -> Int
constrainedBeta = constrainedAlpha

letAlpha :: Int
letAlpha = let one = 1 in letBeta

letBeta :: Int
letBeta = let one = 1 in letAlpha
