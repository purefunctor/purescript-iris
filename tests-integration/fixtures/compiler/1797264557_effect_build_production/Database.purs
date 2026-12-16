module Database (live, replica) where

import Prelude

import Effect (Effect)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build

foreign import open :: Effect Int

connect :: forall r e. Build r e { database :: Int }
connect = do
  database <- Build.liftEffect open
  pure { database }

live :: forall r e. Build r e { database :: Int }
live = Build.shared connect

replica :: forall r e. Build r e { database :: Int }
replica = Build.shared connect
