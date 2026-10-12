package
{
   import Game.System.GameObject.Character.Baal;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2108")]
   public dynamic class baal_mc extends Baal
   {
      
      public function baal_mc()
      {
         super();
         addFrameScript(61,this.frame62,123,this.frame124,244,this.frame245,300,this.frame301);
      }
      
      internal function frame62() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame124() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame245() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame301() : *
      {
         stop();
      }
   }
}

