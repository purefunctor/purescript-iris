module Database (Database, live, markPaid, isPaid) where

import Prelude

import Config (Config(..), DatabaseLocation(..))
import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Unique (Key, unique)

foreign import data Database :: Type
foreign import open :: String -> Effect Database
foreign import initialize :: Database -> Effect Unit
foreign import close :: Database -> Effect Unit
foreign import markPaid :: Database -> String -> Effect Unit
foreign import isPaid :: Database -> String -> Effect Boolean

connect :: forall r e. Has Config r => Eff r e Database
connect = do
  Config config <- Eff.service @Config
  let path = case config.databaseLocation of
        Memory -> ":memory:"
        Path file -> file
  Eff.liftEffect (open path)

databaseKey :: Key { database :: Database }
databaseKey = unique

live :: forall r e. Has Config r => Build r e { database :: Database }
live = Build.sharedKeyed databaseKey do
  database <- Build.resource connect (Eff.liftEffect <<< close)
  Build.liftEffect (initialize database)
  pure { database }
