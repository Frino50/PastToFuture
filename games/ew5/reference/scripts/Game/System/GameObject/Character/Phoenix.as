package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Phoenix extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Phoenix()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:int = 0;
         if(isPaused() == false)
         {
            if(this.currentFrame == 9 || this.currentFrame == 21)
            {
               if(setHitTest(this,this.boxBody,5,0.2,"stun",0.3,3,0))
               {
                  mGF.soundMgr.playSoundEffect("hit_strike3",0.3);
               }
            }
            if(this.currentFrame == 102 || this.currentFrame == 105 || this.currentFrame == 108 || this.currentFrame == 110)
            {
               if(setHitTest(this,this.boxHit,7,0.4,"fly",1.2,3,0.8))
               {
                  _loc2_ = 0;
                  if(this.currentFrame == 102)
                  {
                     _loc2_ = 30;
                  }
                  if(this.currentFrame == 105)
                  {
                     _loc2_ = 50;
                  }
                  if(this.currentFrame == 108)
                  {
                     _loc2_ = 100;
                  }
                  if(this.currentFrame == 110)
                  {
                     _loc2_ = 180;
                  }
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - (Math.random() * 50 + 125),clip.y - _loc2_,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + (Math.random() * 50 + 125),clip.y - _loc2_,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike3",0.8);
               }
               mGF.soundMgr.playSoundEffect("hit_ground3",1);
            }
            if(this.currentFrame == 106)
            {
               mGF.soundMgr.playSoundEffect("voice_phoenix",0.7);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

