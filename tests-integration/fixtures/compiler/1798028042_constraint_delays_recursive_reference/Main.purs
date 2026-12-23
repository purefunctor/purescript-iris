module Main where

class Render a where
  render :: a -> Int

instance Render Int where
  render x = x

keep :: forall a b. a -> b -> a
keep a _ = a

alpha :: forall a. Render a => a -> Int
alpha = keep render beta

beta :: Int -> Int
beta = \x -> alpha x

withRender :: (forall a. Render a => a -> Int) -> Int
withRender f = f 1

gamma :: Int
gamma = withRender (keep render delta)

delta :: Int -> Int
delta = \_ -> gamma
