package
{
   import Game.System.GameObject.Character.Bomber;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1906")]
   public dynamic class bomber_mc extends Bomber
   {
      
      public function bomber_mc()
      {
         super();
         addFrameScript(48,this.frame49,60,this.frame61,126,this.frame127);
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame61() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame127() : *
      {
         stop();
      }
   }
}

