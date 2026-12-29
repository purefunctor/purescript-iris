module Library (class Mark, pair) where

class Mark a
instance Mark Int

worker :: forall a. Mark a => a -> a -> Array a
worker x y = [ x, y ]

pair :: forall a. Mark a => a -> a -> Array a
pair = worker
