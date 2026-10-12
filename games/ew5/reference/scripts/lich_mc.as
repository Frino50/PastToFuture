package
{
   import Game.System.GameObject.Character.Lich;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1488")]
   public dynamic class lich_mc extends Lich
   {
      
      public function lich_mc()
      {
         super();
         addFrameScript(36,this.frame37,60,this.frame61,154,this.frame155,199,this.frame200);
      }
      
      internal function frame37() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame61() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame155() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame200() : *
      {
         stop();
      }
   }
}

