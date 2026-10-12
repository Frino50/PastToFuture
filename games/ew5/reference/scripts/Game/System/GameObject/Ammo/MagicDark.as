package Game.System.GameObject.Ammo
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class MagicDark extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var casterClip:* = null;
      
      public function MagicDark()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         this.casterClip = null;
      }
      
      public function init(param1:*, param2:*, param3:int = 0, param4:int = 0, param5:Number = 1) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.casterClip = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param3;
         this.y = param4;
         this.scaleX = this.scaleY = param5;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.mGF.soundMgr.playSoundEffect("se_swoosh",0.3);
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.play();
         }
         return this._is_paused;
      }
      
      private function update() : *
      {
         if(this.casterClip)
         {
            if(this.casterClip.isKOED())
            {
               this.casterClip = null;
            }
         }
         if(this.casterClip)
         {
            if(this.currentFrame == 5 || this.currentFrame == 10)
            {
               if(this.casterClip.setHitTest(this.casterClip,this.boxHit,4,0.3,"stun",1,7,0))
               {
                  if(this.casterClip.isFaceLeft())
                  {
                     this.mGF.effectMgr.slashEffect(this.x - 50 + Math.random() * 100,this.y - 30 + Math.random() * 30,1,-1);
                  }
                  else
                  {
                     this.mGF.effectMgr.slashEffect(this.x - 50 + Math.random() * 100,this.y - 30 + Math.random() * 30,1,1);
                  }
                  this.mGF.soundMgr.playSoundEffect("hit_stab3",0.3);
               }
            }
            if(this.currentFrame == 22)
            {
               if(this.casterClip.setHitTest(this.casterClip,this.boxHit,4,0.4,"stun",1,-6,0))
               {
                  if(this.casterClip.isFaceLeft())
                  {
                     this.mGF.effectMgr.slashEffect(this.x - 50 + Math.random() * 100,this.y - 30 + Math.random() * 30,1,-1);
                  }
                  else
                  {
                     this.mGF.effectMgr.slashEffect(this.x - 50 + Math.random() * 100,this.y - 30 + Math.random() * 30,1,1);
                  }
               }
               this.mGF.soundMgr.playSoundEffect("hit_stab3",0.3);
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

