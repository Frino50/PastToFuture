package
{
   import Game.System.GameObject.Character.Goblin;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2791")]
   public dynamic class goblin_yellow_mc extends Goblin
   {
      
      public function goblin_yellow_mc()
      {
         super();
         addFrameScript(47,this.frame48,67,this.frame68,93,this.frame94,114,this.frame115,123,this.frame124,133,this.frame134,153,this.frame154,179,this.frame180);
      }
      
      internal function frame48() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame68() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame94() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame115() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame124() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame134() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame154() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame180() : *
      {
         stop();
      }
   }
}

